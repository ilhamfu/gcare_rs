use sqlx::{postgres::PgRow, PgConnection, Row};

pub struct CreateMediaUploadUrl {
    pub id: String,
    pub session_id: String,
    pub media_type: String,
    pub request_url: String,
    pub media_name: String,
}

pub async fn create_media_upload_url(
    conn: &mut PgConnection,
    input: CreateMediaUploadUrl,
) -> sqlx::Result<String> {
    sqlx::query(
        r#"insert into media_upload_url(
            id,
            session_id,
            media_type,
            request_url,
            media_name
        ) values ($1,$2,$3,$4,$5) returning id"#,
    )
    .bind(input.id)
    .bind(input.session_id)
    .bind(input.media_type)
    .bind(input.request_url)
    .bind(input.media_name)
    .try_map(|row: PgRow| row.try_get("id"))
    .fetch_one(conn)
    .await
}
