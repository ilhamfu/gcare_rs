use sqlx::PgConnection;

use crate::dto::UtcDateTime;

pub async fn mark_media_upload_url_as_used(
    conn: &mut PgConnection,
    url_id: &str,
    used_at: UtcDateTime,
) -> sqlx::Result<()> {
    sqlx::query("update media_upload_url set used_at = $1 where id = $2")
        .bind(used_at)
        .bind(url_id)
        .execute(conn)
        .await?;

    Ok(())
}
