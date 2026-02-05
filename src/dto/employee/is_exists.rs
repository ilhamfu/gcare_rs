use sqlx::{postgres::PgRow, PgConnection, Row};

pub async fn is_unmapped_employee_with_id_existst(
    conn: &mut PgConnection,
    id: i32,
) -> sqlx::Result<(bool, bool)> {
    sqlx::query("select exists (select 1 from users where person_id = $1) as user_mapped, exists(select 1 from employee where person_id=$1) as employee_exists")
    .bind(id)
        .try_map(|row:PgRow|Ok((row.try_get("employee_exists")?,row.try_get("user_mapped")?)))
        .fetch_one(conn)
        .await
}
