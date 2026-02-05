use sqlx::{Acquire, PgConnection, Postgres};

use crate::{server::state::AppRepo, util::generate_ids};

pub struct CreateMediaUploadUrl {
    pub session_id: String,
    pub media_type: String,
    pub request_url: String,
    pub index: i32,
}

impl CreateMediaUploadUrl {
    pub async fn perform(self, repo: &mut PgConnection) -> Result<String, sqlx::Error> {
        let id = generate_ids(20);

        let q = "insert into media_upload_url (id, media_type,file_index,request_url, session_id) values ($1,$2,$3,$4,$5)";

        sqlx::query(q)
            .bind(&id)
            .bind(self.media_type)
            .bind(self.index)
            .bind(self.request_url)
            .bind(self.session_id)
            .execute(&mut *repo)
            .await?;

        Ok(id)
    }
}
