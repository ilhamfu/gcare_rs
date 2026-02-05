use sqlx::PgConnection;

use super::UtcDateTime;
pub async fn extend_session_expiry_time(
    conn: &mut PgConnection,
    session_id: &str,
    new_exipiry_time: UtcDateTime,
) -> sqlx::Result<()> {
    sqlx::query("update sessions set expired_at = $1 where id = $2")
        .bind(new_exipiry_time)
        .bind(session_id)
        .execute(conn)
        .await?;
    Ok(())
}
