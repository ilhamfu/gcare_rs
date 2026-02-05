use std::collections::HashMap;

use tracing::{debug, error, trace, warn};

use crate::{
    dto::{
        auth::hasher::hash_password,
        employee::{CreateEmployeeInput, Employee, EmployeeFilter},
        CreatePersonInput, CreateUserInput, Person, PersonFilter, PersonSex,
    },
    server::state::AppRepo,
};

use self::hasher::verify_password;

use super::{PgGettable, User, UserFilter};

mod hasher;

#[derive(Debug, serde::Deserialize)]
pub struct LoginInput {
    pub credential: String,
    pub password: String,
}

impl LoginInput {
    async fn validate(&self) -> Result<(), (&str, &str)> {
        if self.credential.is_empty() {
            return Err(("credential", "username tidak valid"));
        }

        if self.password.is_empty() {
            return Err(("password", "password tidak valid"));
        }

        Ok(())
    }
    pub async fn process_input(
        self,
        app_state: &AppRepo,
        error_hash: &mut HashMap<String, String>,
    ) -> Option<User<i32>> {
        if let Err((field, value)) = self.validate().await {
            error_hash.insert(field.to_owned(), value.to_owned());
        }
        match self.process(app_state).await {
            Ok(Some(item)) => Some(item),
            Ok(None) => {
                error_hash.insert(
                    "credential".to_owned(),
                    "username atau password tidak cocok atau tidak terdaftar".to_owned(),
                );
                None
            }
            Err(err) => {
                tracing::error!("error when processing data: {err}");
                panic!()
            }
        }
    }

    async fn process(self, app_state: &AppRepo) -> Result<Option<User<i32>>, sqlx::Error> {
        match User::<i32>::get_one(
            &app_state.pool,
            [UserFilter::Username(String::from(&self.credential))],
        )
        .await
        {
            Ok(user) => {
                if verify_password(app_state, &user.hashed_password, &self.password).unwrap() {
                    Ok(Some(user))
                } else {
                    Ok(None)
                }
            }
            Err(sqlx::Error::RowNotFound) => {
                debug!(
                    "user with username `{}` is not found in main database",
                    &self.credential
                );
                if let Some(ref khanza) = app_state.khanza {
                    let khanza_employee = khanza
                        .get_employee_by_cred(&self.credential, &self.password)
                        .await?;

                    warn!("{}", khanza_employee.identity_number);
                    let mut rx = app_state.pool.begin().await?;

                    let person_id = match Person::get_one(
                        &mut *rx,
                        [PersonFilter::IdentityNumber(
                            khanza_employee.identity_number.to_owned(),
                        )],
                    )
                    .await
                    .map(|person| person.id)
                    {
                        Err(sqlx::Error::RowNotFound) => {
                            CreatePersonInput {
                                identity_number: khanza_employee.identity_number.to_owned(),
                                name: khanza_employee.name.to_owned(),
                                sex: match khanza_employee.sex {
                                    gcare_khanza::KhanzaSex::Male => PersonSex::Male,
                                    gcare_khanza::KhanzaSex::Female => PersonSex::Female,
                                },
                                birthdate: khanza_employee.birthdate,
                            }
                            .execute(&mut rx)
                            .await?
                        }

                        other => other?,
                    };

                    match Employee::<i32, i32>::get_one(&mut *rx, [EmployeeFilter::Id(person_id)])
                        .await
                        .map(|employee| employee.person)
                    {
                        Err(sqlx::Error::RowNotFound) => {
                            CreateEmployeeInput {
                                person_id,
                                employee_code: self.credential.to_owned(),
                                department_id: 1,
                            }
                            .execute(&mut rx)
                            .await?
                        }
                        other => other?,
                    };

                    let user_id = CreateUserInput {
                        username: self.credential.to_owned(),
                        hashed_password: hash_password(app_state, &self.password).unwrap(),
                        person_id: Some(person_id),
                    }
                    .process_with_pool(&mut rx)
                    .await?;

                    let res = User::get_one(&app_state.pool, [UserFilter::Id(user_id)])
                        .await
                        .map(Some);
                    rx.commit().await?;

                    res
                } else {
                    trace!("khanza is not connected, skipping merging data from khanza");
                    Ok(None)
                }
            }
            Err(other) => {
                error!(error=%other,"error when fetching data from db");
                Err(other)
            }
        }
    }
}
