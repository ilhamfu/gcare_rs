use sqlx::{postgres::PgRow, PgConnection, Row};

use crate::dto::UtcDateTime;

pub struct CreatePatientInput {
    pub person_id: i32,
    pub registered_at: UtcDateTime,
    pub code: String,
}

pub async fn create_patient(
    conn: &mut PgConnection,
    input: CreatePatientInput,
) -> sqlx::Result<i32> {
    sqlx::query(
        r#"
        insert into patient (
            person_id,
            registered_at,
            code,
            created_at,
            updated_at
        ) values (
            $1,
            $2,
            $3,
            NOW(),
            NOW()
        ) returning person_id
    "#,
    )
    .bind(input.person_id)
    .bind(input.registered_at)
    .bind(input.code)
    .try_map(|row: PgRow| row.try_get("person_id"))
    .fetch_one(conn)
    .await
}
