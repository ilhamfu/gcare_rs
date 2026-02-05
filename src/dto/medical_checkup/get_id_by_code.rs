use sqlx::{postgres::PgRow, PgConnection, Row};

pub async fn get_medical_checkup_id_by_code(
    conn: &mut PgConnection,
    code: &str,
) -> sqlx::Result<Option<i32>> {
    sqlx::query("select id from medical_checkup where code = $1")
        .bind(code)
        .try_map(|row: PgRow| row.try_get("id"))
        .fetch_optional(conn)
        .await
}
