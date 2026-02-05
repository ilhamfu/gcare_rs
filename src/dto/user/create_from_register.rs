use sqlx::{postgres::PgRow, PgConnection, Row};

#[derive(Default)]
pub struct RegisterInput {
    pub username: String,
    pub email: String,
    pub password: String,
}

pub async fn create_user_from_register(
    conn: &mut PgConnection,
    input: RegisterInput,
) -> sqlx::Result<i32> {
    let id = sqlx::query(
        "insert into users (username,email,hashed_password,new_user) values ($1,$2,$3,true) returning id",
    )
    .bind(input.username)
    .bind(input.email)
    .bind(input.password)
    .try_map(|row: PgRow| row.try_get("id"))
    .fetch_one(&mut *conn)
    .await?;

    sqlx::query("insert into user_role(user_id,role_id) values ($1,'new_user') ")
        .bind(id)
        .execute(&mut *conn)
        .await?;

    Ok(id)
}
