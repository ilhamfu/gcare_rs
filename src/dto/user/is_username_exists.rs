use sqlx::{postgres::PgRow, PgConnection, Row};

pub async fn is_user_with_username_exists(
    conn: &mut PgConnection,
    username: &str,
) -> sqlx::Result<bool> {
    sqlx::query("select count(*) > 0 as ada from users where username = $1")
        .bind(username)
        .try_map(|row: PgRow| row.try_get("ada"))
        .fetch_one(conn)
        .await
}

pub async fn is_user_with_email_exists(
    conn: &mut PgConnection,
    username: &str,
) -> sqlx::Result<bool> {
    sqlx::query("select count(*) > 0 as ada from users where email = $1")
        .bind(username)
        .try_map(|row: PgRow| row.try_get("ada"))
        .fetch_one(conn)
        .await
}
