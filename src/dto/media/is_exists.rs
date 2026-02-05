use sqlx::{postgres::PgRow, PgConnection, Row};

pub async fn is_media_with_id_exists(conn: &mut PgConnection, id: i32) -> sqlx::Result<bool> {
    sqlx::query("select count(*)>0 as is_exists from media where expired_at is null and id = $1")
        .bind(id)
        .try_map(|row: PgRow| row.try_get("is_exists"))
        .fetch_one(conn)
        .await
}
