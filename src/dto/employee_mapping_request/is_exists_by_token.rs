use sqlx::{postgres::PgRow, PgConnection, Row};

pub async fn is_valid_employee_mapping_request_exists_by_token(
    conn: &mut PgConnection,
    token: &str,
) -> sqlx::Result<bool> {
    sqlx::query("select exists( select 1 from employee_mapping_request where token = $1 and validated_by_id is null) as ada")
    .bind(token).try_map(|row:PgRow| row.try_get("ada")).fetch_one(conn).await
}
