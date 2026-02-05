use crate::server::state::AppRepo;

pub struct DeleteEducationInput {
    pub education_id: i32,
}
impl DeleteEducationInput {
    pub async fn perform(self, state: &AppRepo) -> Result<(), sqlx::Error> {
        let q = "delete from mc_education where id = $1";
        sqlx::query(q)
            .bind(self.education_id)
            .execute(&state.pool)
            .await?;
        Ok(())
    }
}
