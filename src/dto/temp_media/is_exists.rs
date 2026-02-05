use sqlx::{postgres::PgRow, PgConnection, Row};

pub async fn is_temp_media_with_id_exists(conn: &mut PgConnection, id: i32) -> sqlx::Result<bool> {
    sqlx::query(
        "select count(*)>0 as is_exists from temp_media where expired_at is not null and id = $1",
    )
    .bind(id)
    .try_map(|row: PgRow| row.try_get("is_exists"))
    .fetch_one(conn)
    .await
}
