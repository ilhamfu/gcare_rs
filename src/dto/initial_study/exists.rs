use sqlx::{postgres::PgRow, PgConnection, Row};

pub async fn is_initial_study_with_medical_checkup_id_is_exists(
    conn: &mut PgConnection,
    mc_id: i32,
) -> sqlx::Result<bool> {
    sqlx::query(
        "select count(*) > 0 as exists from education_initial_study where medical_checkup_id = $1",
    )
    .bind(mc_id)
    .try_map(|row: PgRow| row.try_get("exists"))
    .fetch_one(conn)
    .await
}
