use sqlx::PgConnection;

use crate::dto::PrefixedFromRow;

use super::MediaUploadUrl;

pub struct MediaUploadUrlGetByIdFilter {
    pub session: String,
}

pub async fn get_media_upload_url_by_id_and_session(
    conn: &mut PgConnection,
    url_id: String,
    session_id: String,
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
            used_at is null
            and session_id = $1
            and id = $2"#,
    )
    .bind(session_id)
    .bind(url_id)
    .try_map(|row| MediaUploadUrl::from_row_prefix(&row, "med_upl_url"))
    .fetch_optional(conn)
    .await
}
