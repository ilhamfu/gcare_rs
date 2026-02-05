use sqlx::PgConnection;

use crate::dto::PrefixedFromRow;

use super::TempMedia;

pub async fn get_temp_media(conn: &mut PgConnection, id: i32) -> sqlx::Result<Option<TempMedia>> {
    sqlx::query(
        r#"select
        id as temp_med__id,
        filename as temp_med__filename,
        mime_type as temp_med__mime_type,
        size as temp_med__size,
        uri as temp_med__uri,
        media_type as temp_med__media_type,
        created_at as temp_med__created_at,
        updated_at as temp_med__updated_at,
        deleted_at as temp_med__deleted_at,
        expired_at as temp_med__expired_at
        from temp_media where id = $1
    "#,
    )
    .bind(id)
    .try_map(|row| TempMedia::from_row_prefix(&row, "temp_med"))
    .fetch_optional(conn)
    .await
}
