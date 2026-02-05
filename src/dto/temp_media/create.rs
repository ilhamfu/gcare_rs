use chrono::{Duration, Local};
use sqlx::{postgres::PgRow, PgConnection, Row};

pub struct TemporaryMediaCreateInput {
    pub filename: String,
    pub mime_type: String,
    pub uri: String,
    pub media_type: String,

    pub size: i32,
    pub expired_at: chrono::DateTime<chrono::Local>,
}

pub async fn create_temporary_media(
    conn: &mut PgConnection,
    input: TemporaryMediaCreateInput,
) -> sqlx::Result<i32> {
    sqlx::query(
        r#"insert into temp_media (
        filename,
        mime_type,
        size,
        uri,
        media_type,
        expired_at,
        created_at,
        updated_at
    ) values ($1,$2,$3,$4,$5,$6,NOW(),NOW())
    returning id
    "#,
    )
    .bind(input.filename)
    .bind(input.mime_type)
    .bind(input.size)
    .bind(input.uri)
    .bind(input.media_type)
    .bind(input.expired_at)
    .try_map(|row: PgRow| row.try_get("id"))
    .fetch_one(conn)
    .await
}
