use sqlx::PgConnection;

pub struct UpdateSessionExpirationTime {
    pub session_id: String,
    pub new_time: chrono::DateTime<chrono::Local>,
}

impl UpdateSessionExpirationTime {
    pub async fn update(self, pool: &mut PgConnection) -> Result<(), sqlx::Error> {
        let q = "update sessions set expired_at = $1 where id = $2";
        sqlx::query(q)
            .bind(self.new_time)
            .bind(self.session_id)
            .execute(pool)
            .await?;

        Ok(())
    }
}
