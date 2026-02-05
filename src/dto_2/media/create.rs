use sqlx::{postgres::PgRow, PgConnection, Row};

use crate::server::state::AppRepo;

pub struct CreateMediaInput {
    pub filename: String,
    pub mime_type: String,
    pub size: i32,
    pub uri: String,
}

impl CreateMediaInput {
    pub async fn perform(self, repo: &AppRepo) -> Result<i32, sqlx::Error> {
        let q = "insert into media (filename,mime_type,size,uri) values ($1,$2,$3) returning id";
        sqlx::query(q)
            .bind(self.filename)
            .bind(self.mime_type)
            .bind(self.size)
            .bind(self.uri)
            .try_map(|item: PgRow| item.try_get("id"))
            .fetch_one(&repo.pool)
            .await
    }
}

pub struct CreateTempMediaInput {
    pub filename: String,
    pub mime_type: String,
    pub uri: String,
    pub media_type: String,

    pub size: i32,
    pub expired_at: chrono::DateTime<chrono::Local>,
}

impl CreateTempMediaInput {
    pub async fn perform(self, repo: &AppRepo) -> Result<i32, sqlx::Error> {
        let mut acc = repo.pool.acquire().await?;
        self.pg_perform(&mut acc).await
    }
    pub async fn pg_perform(self, acc: &mut PgConnection) -> Result<i32, sqlx::Error> {
        let q = "insert into media (filename,media_type,mime_type,size,expired_at,uri) values ($1,$2,$3,$4,$5,$6) returning id";
        sqlx::query(q)
            .bind(self.filename)
            .bind(self.media_type)
            .bind(self.mime_type)
            .bind(self.size)
            .bind(self.expired_at)
            .bind(self.uri)
            .try_map(|item: PgRow| item.try_get("id"))
            .fetch_one(&mut *acc)
            .await
    }
}
