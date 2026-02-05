use sqlx::PgConnection;
pub async fn clear_session_auth(conn: &mut PgConnection, session_id: &str) -> sqlx::Result<()> {
    sqlx::query("update sessions set user_id = NULL, expired_at = NULL where id = $1")
        .bind(session_id)
        .execute(conn)
        .await?;
    Ok(())
}
