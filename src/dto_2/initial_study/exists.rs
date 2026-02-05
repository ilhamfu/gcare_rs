use sqlx::{postgres::PgRow, Acquire, Postgres, QueryBuilder, Row};

pub struct InitialStudyExists {
    pub medical_checkup_id: Option<i32>,
}

impl InitialStudyExists {
    pub async fn perform<'a, 'c, A>(self, ext: A) -> Result<i64, sqlx::Error>
    where
        A: 'c + Acquire<'a, Database = Postgres> + Send + Sync,
    {
        let mut conn = ext.acquire().await?;
        let mut q =
            QueryBuilder::new("select count(*) as count from education_initial_study where true ");

        if let Some(med_check_id) = self.medical_checkup_id {
            q.push("and medical_checkup_id = ").push_bind(med_check_id);
        }

        q.build()
            .try_map(|item: PgRow| item.try_get("count"))
            .fetch_one(&mut *conn)
            .await
    }
}
