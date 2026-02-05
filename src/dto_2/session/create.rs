use serde::Serialize;
use sqlx::{postgres::PgRow, PgConnection, Row};

use super::SessionPayload;

pub struct CreateSession {
    pub id: String,
    pub user_id: Option<i32>,
    pub device_id: String,
    pub issued_at: chrono::DateTime<chrono::Local>,
    pub expierd_at: Option<chrono::DateTime<chrono::Local>>,
}

impl CreateSession {
    pub async fn create(self, pool: &mut PgConnection) -> Result<String, sqlx::Error> {
        let query = "insert into sessions(id,user_id,device_id,expired_at,issued_at,payload) values ($1,$2,$3,$4,$5,$6) returning id";

        sqlx::query(query)
            .bind(&self.id)
            .bind(self.user_id)
            .bind(&self.device_id)
            .bind(self.expierd_at)
            .bind(self.issued_at)
            .bind(sqlx::types::Json(SessionPayload::default()))
            .try_map(|row: PgRow| row.try_get::<String, _>("id"))
            .fetch_one(pool)
            .await
    }
}
