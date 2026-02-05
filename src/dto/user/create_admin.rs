use sqlx::{postgres::PgRow, PgConnection, Row};

pub async fn create_admin_user(
    conn: &mut PgConnection,
    username: &str,
    email: &str,
    candidate_password: &str,
) -> sqlx::Result<()> {
    let id: i32 = sqlx::query(
        "insert into users (username,email,hashed_password,new_user,created_at,updated_at) 
            values ($1,$2,$3,false,NOW(),NOW()) returning id",
    )
    .bind(username)
    .bind(email)
    .bind(candidate_password)
    .try_map(|row: PgRow| row.try_get("id"))
    .fetch_one(&mut *conn)
    .await?;
    sqlx::query("insert into user_role(user_id,role_id) values ($1,'adm')")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}
