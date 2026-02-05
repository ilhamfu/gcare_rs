use sqlx::PgConnection;

pub struct VerifyManyEducation {
    pub education_ids: Vec<i32>,
    pub verified_at: chrono::DateTime<chrono::Local>,
    pub verified_by: i32,
    pub signature_media_id: i32,
}

impl VerifyManyEducation {
    pub async fn perform_pg(self, conn: &mut PgConnection) -> sqlx::Result<()> {
        let q  = "update mc_education set verified_at=$1,verified_by_id=$2,signature_media_id=$3 where id = ANY($4)";

        sqlx::query(q)
            .bind(self.verified_at)
            .bind(self.verified_by)
            .bind(self.signature_media_id)
            .bind(self.education_ids)
            .execute(conn)
            .await?;
        Ok(())
    }
}
