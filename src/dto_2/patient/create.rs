use sqlx::PgConnection;

pub struct CreatePatientInput {
    pub person_id: i32,
    pub code: String,
    pub registered_at: chrono::DateTime<chrono::Local>,
}

impl CreatePatientInput {
    pub async fn perform(self, conn: &mut PgConnection) -> Result<i32, sqlx::Error> {
        let q = "insert into patient(person_id, code, registered_at) values ($1,$2,$3) returning person_id";
        sqlx::query(q)
            .bind(self.person_id)
            .bind(self.code)
            .bind(self.registered_at)
            .execute(conn)
            .await?;

        Ok(self.person_id)
    }
}
