use sqlx::PgConnection;

pub async fn remove_new_user_role(conn: &mut PgConnection, id: i32) -> sqlx::Result<()> {
    sqlx::query("delete from user_role where user_id = $1 and role_id = 'new_user'")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn add_employee_role_to_user(conn: &mut PgConnection, id: i32) -> sqlx::Result<()> {
    sqlx::query("insert into user_role(user_id,role_id) values ($1,'emp')")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}
