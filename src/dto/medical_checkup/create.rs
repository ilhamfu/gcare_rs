use sqlx::{postgres::PgRow, PgConnection, Row};

use crate::dto::UtcDateTime;

pub struct CreateMedicalCheckup {
    pub patient_id: i32,
    pub code: String,
    pub registered_at: UtcDateTime,
}

pub async fn create_medical_checkup(
    con: &mut PgConnection,
    input: CreateMedicalCheckup,
) -> sqlx::Result<i32> {
    sqlx::query(
        r#"
        insert into medical_checkup(
            patient_id,
            code,
            registered_at,
            created_at,
            updated_at
        ) values (
            $1,
            $2,
            $3,
            NOW(),
            NOW()
        ) returning id
    "#,
    )
    .bind(input.patient_id)
    .bind(input.code)
    .bind(input.registered_at)
    .try_map(|row: PgRow| row.try_get("id"))
    .fetch_one(con)
    .await
}
