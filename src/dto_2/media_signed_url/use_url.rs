use sqlx::PgConnection;

use crate::server::state::AppRepo;

pub struct UseMediaUploadUrl {
    pub id: String,
    pub used_at: chrono::DateTime<chrono::Local>,
}

impl UseMediaUploadUrl {
    pub async fn perform(self, repo: &AppRepo) -> Result<(), sqlx::Error> {
        let mut acc = repo.pool.acquire().await?;
        self.pg_peform(&mut acc).await
    }
    pub async fn pg_peform(self, acc: &mut PgConnection) -> Result<(), sqlx::Error> {
        let q = "update media_upload_url set used_at = $1 where id=$2";

        sqlx::query(q)
            .bind(self.used_at)
            .bind(self.id)
            .execute(&mut *acc)
            .await?;
        Ok(())
    }
}
