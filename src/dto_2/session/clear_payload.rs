use sqlx::types::Json;

use crate::server::state::AppRepo;

use super::SessionPayload;

pub struct ClearSessionPayload {
    pub session_id: String,
}

impl ClearSessionPayload {
    pub async fn perform(self, state: &AppRepo) -> Result<(), sqlx::Error> {
        let q = "update sessions set payload = $1 where id = $2";
        sqlx::query(q)
            .bind(Json(SessionPayload::default()))
            .bind(self.session_id)
            .execute(&state.pool)
            .await?;
        Ok(())
    }
}
