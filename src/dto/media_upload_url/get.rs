use sqlx::PgConnection;

use crate::dto::PrefixedFromRow;

use super::MediaUploadUrl;

pub struct MediaUploadUrlGetFilter {
    pub session: String,
    pub media_type: String,

    pub request_url: String,
    pub media_name: String,
}

pub async fn get_media_upload_url(
    conn: &mut PgConnection,
    filter: MediaUploadUrlGetFilter,
) -> sqlx::Result<Option<MediaUploadUrl>> {
    sqlx::query(
        r#"select 
            id as med_upl_url__id,
            media_type as med_upl_url__media_type,
            session_id as med_upl_url__session_id,
            request_url as med_upl_url__request_url,
            media_name as med_upl_url__media_name,
            used_at as med_upl_url__used_at
        from media_upload_url
        where
            session_id = $1
            and used_at is null
            and media_type = $2
            and request_url = $3 
            and media_name = $4"#,
    )
    .bind(filter.session)
    .bind(filter.media_type)
    .bind(filter.request_url)
    .bind(filter.media_name)
    .try_map(|row| MediaUploadUrl::from_row_prefix(&row, "med_upl_url"))
    .fetch_optional(conn)
    .await
}
