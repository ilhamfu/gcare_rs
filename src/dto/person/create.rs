use chrono::NaiveDate;
use sqlx::{PgConnection, Row};

use crate::dto::UtcDateTime;

use super::PersonSex;

pub struct CreatePersonInput {
    pub identity_number: String,
    pub name: String,
    pub sex: PersonSex,
    pub birthdate: NaiveDate,
    pub registered_at: UtcDateTime,
}

pub async fn create_person(conn: &mut PgConnection, input: CreatePersonInput) -> sqlx::Result<i32> {
    sqlx::query(
        r#"
        insert into person (
            identity_number,
            name,
            sex,
            birthdate,
            created_at,
            updated_at
        ) values (
            $1,
            $2,
            $3,
            $4,
            NOW(),
            NOW()
        )
        returning id
    "#,
    )
    .bind(input.identity_number)
    .bind(input.name)
    .bind(input.sex)
    .bind(input.birthdate)
    .bind(input.registered_at)
    .try_map(|row: sqlx::postgres::PgRow| row.try_get("id"))
    .fetch_one(conn)
    .await
}
