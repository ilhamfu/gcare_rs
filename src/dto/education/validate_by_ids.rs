use sqlx::{postgres::PgRow, PgConnection, Row};

pub async fn validate_unverified_education_by_ids(
    conn: &mut PgConnection,
    ids: &[i32],
) -> sqlx::Result<Vec<i32>> {
    sqlx::query("select id from mc_education where id = ANY($1)")
        .bind(ids)
        .try_map(|row: PgRow| row.try_get("id"))
        .fetch_all(conn)
        .await
}
