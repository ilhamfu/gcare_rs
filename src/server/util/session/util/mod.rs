use std::{collections::BTreeMap, convert::Infallible, sync::Arc};

use axum::{
    extract::{FromRequestParts, OriginalUri, State},
    response::Redirect,
    Extension,
};
use axum_extra::routing::TypedPath;
use chrono::{Duration, Local};
use serde_json::json;
use sqlx::{types::Json, PgConnection};

use crate::{
    dto::{
        create_media_upload_url, get_media_upload_url, MediaUploadUrlGetFilter,
        SessionForMiddleware,
    },
    server::{
        errors::Error,
        route::{DashboardRoute, LoginRoute, NewUserRoute},
        state::AppRepo,
        util::{file_upload::media_types::MediaProcessor, redirect_or_back::RedirectOrBack},
        RouteResult,
    },
    util::generate_ids,
};

mod logged_in;
pub use logged_in::*;

pub enum UserRole {
    Admin,
    Patient,
    Employee,
    NewUser,
}

impl std::fmt::Display for UserRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            UserRole::Admin => "adm",
            UserRole::Patient => "pat",
            UserRole::Employee => "emp",

            UserRole::NewUser => "new_user",
        })
    }
}

#[derive(FromRequestParts)]
pub struct StateWithSession {
    #[from_request(via(State))]
    pub state: AppRepo,
    #[from_request(via(Extension))]
    pub session: Arc<SessionForMiddleware>,
    pub original_url: OriginalUri,
    pub redirect: RedirectOrBack,
}

impl std::ops::Deref for StateWithSession {
    type Target = AppRepo;
    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl StateWithSession {
    pub async fn set_user(&self, user_id: i32) -> RouteResult<()> {
        let q = "update sessions set user_id = $1,expired_at=$2 where id = $3";
        let now = Local::now()
            .checked_add_signed(Duration::seconds(5 * 60))
            .ok_or(Error::other(
                "error when creating date time for session expiration",
            ))?;

        sqlx::query(q)
            .bind(user_id)
            .bind(now)
            .bind(&self.session.id)
            .execute(&self.state.pool)
            .await?;

        Ok(())
    }

    pub async fn clear_user(&self) -> RouteResult<()> {
        let q = "update sessions set user_id = NULL,expired_at = NULL where id = $1";
        sqlx::query(q)
            .bind(&self.session.id)
            .execute(&self.state.pool)
            .await?;

        Ok(())
    }

    pub async fn set_error(&self, error: BTreeMap<String, String>) -> Result<(), Infallible> {
        let mut payload = self.session.payload.clone();
        payload.errors.0 = error;

        let q = "update sessions set payload = $2 where id = $1";
        sqlx::query(q)
            .bind(&self.session.id)
            .bind(Json(payload))
            .execute(&self.state.pool)
            .await
            .unwrap();

        Ok(())
    }

    pub fn logged_in(&self) -> RouteResult<()> {
        if self.session.user_id.is_some() {
            Ok(())
        } else {
            let from = json!({
                "from":self.original_url.to_string()
            });
            Err(crate::server::errors::Error::Redirect(Redirect::to(
                &LoginRoute.with_query_params(from).to_string(),
            )))
        }
    }

    pub fn not_logged_in(&self) -> RouteResult<()> {
        if self.session.user_id.is_none() {
            Ok(())
        } else {
            Err(self.redirect.redirect_to(DashboardRoute).into())
        }
    }

    pub fn is_roles_or(&self, role: UserRole) -> RouteResult<()> {
        self.logged_in()?;

        if self
            .session
            .user
            .as_ref()
            .is_some_and(|usr| usr.roles.contains(&role.to_string()))
        {
            Ok(())
        } else {
            Err(crate::server::errors::Error::bad_request(&format!(
                "user doesn't have '{role}' role"
            )))
        }
    }

    pub fn employee_id(&self) -> i32 {
        self.session
            .user
            .as_ref()
            .and_then(|item| item.person.as_ref())
            .and_then(|item| item.employee.as_ref())
            .map(|item| item.person_id)
            .expect("logged in user is not employee or doesn't exists")
    }

    pub fn patient_id(&self) -> i32 {
        self.session
            .user
            .as_ref()
            .and_then(|item| item.person.as_ref())
            .and_then(|item| item.patient.as_ref())
            .map(|item| item.person_id)
            .expect("logged in user is not patient or doesn't exists")
    }

    pub async fn generate_media_url<T>(
        &self,
        conn: &mut PgConnection,
        media_name: &str,
    ) -> RouteResult<String>
    where
        T: MediaProcessor,
    {
        let media_type = T::MEDIA_NAME;

        Ok(
            match get_media_upload_url(
                &mut *conn,
                MediaUploadUrlGetFilter {
                    session: self.session.id.to_owned(),
                    media_type: media_type.to_owned(),
                    request_url: self.original_url.0.to_string(),
                    media_name: media_name.to_owned(),
                },
            )
            .await?
            {
                Some(item) => item.id,
                None => {
                    create_media_upload_url(
                        &mut *conn,
                        crate::dto::CreateMediaUploadUrl {
                            id: generate_ids(40),
                            session_id: self.session.id.to_owned(),
                            media_type: media_type.to_owned(),
                            request_url: self.original_url.0.to_string(),
                            media_name: media_name.to_owned(),
                        },
                    )
                    .await?
                }
            },
        )
    }
}
