use sqlx::PgConnection;

use crate::dto::PrefixedFromRow;

use super::Media;

pub struct NewMediaProperty {
    pub uri: String,
    pub filename: String,
}

pub async fn create_media_from_temporary_media(
    conn: &mut PgConnection,
    temp_media_id: i32,
    new_property: NewMediaProperty,
) -> sqlx::Result<Media> {
    sqlx::query(
        r#"insert into media(
            filename,
            uri,
            mime_type,
            size,
            created_at,
            updated_at
        ) select $1,$2,mime_type,size,NOW(),NOW() from temp_media where id = $3
        returning 
            id as med__id,
            filename as med__filename,
            mime_type as med__mime_type,
            size as med__size,
            uri as med__uri,
            created_at as med__created_at,
            updated_at as med__updated_at,
            deleted_at as med__deleted_at"#,
    )
    .bind(new_property.filename)
    .bind(new_property.uri)
    .bind(temp_media_id)
    .try_map(|row| Media::from_row_prefix(&row, "med"))
    .fetch_one(conn)
    .await
}
