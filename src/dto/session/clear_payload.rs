use sqlx::PgConnection;

pub async fn clear_session_payload(conn: &mut PgConnection, session_id: &str) -> sqlx::Result<()> {
    sqlx::query("update sessions set payload = NULL where id = $1")
        .bind(session_id)
        .execute(conn)
        .await?;
    Ok(())
}
