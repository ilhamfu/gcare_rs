use sqlx::{postgres::PgRow, PgConnection, Row};

pub struct CreateUserInput {
    pub username: String,
    pub hashed_password: String,
    pub person_id: Option<i32>,
}

impl CreateUserInput {
    pub async fn process_with_pool(self, conn: &mut PgConnection) -> Result<i32, sqlx::Error> {
        let q =
            "insert into users (username,hashed_password,person_id) values ($1,$2,$3) returning id";

        sqlx::query(q)
            .bind(self.username.to_owned())
            .bind(self.hashed_password.to_owned())
            .bind(self.person_id)
            .try_map(|row: PgRow| row.try_get("id"))
            .fetch_one(&mut *conn)
            .await
    }
}
