use sqlx::{postgres::PgRow, PgConnection, Row};

pub async fn is_valid_employee_mapping_request_exists_by_user_id(
    conn: &mut PgConnection,
    id: i32,
) -> sqlx::Result<bool> {
    let q = "select exists( select 1 from employee_mapping_request where user_id = $1 or ( accepted is null or not accepted)) as ada";

    sqlx::query(q)
        .bind(id)
        .try_map(|row: PgRow| row.try_get("ada"))
        .fetch_one(conn)
        .await
}
