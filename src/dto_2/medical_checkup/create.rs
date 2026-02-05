use sqlx::{postgres::PgRow, PgConnection, Row};

pub struct CreateMedicalCheckup {
    pub code: String,
    pub patient_id: i32,
    pub registered_at: chrono::DateTime<chrono::Local>,
}

impl CreateMedicalCheckup {
    pub async fn perform(self, conn: &mut PgConnection) -> Result<i32, sqlx::Error> {
        let q = "insert into medical_checkup(code,patient_id,registered_at,created_at,updated_at) values ($1,$2,$3,$4,$5) returning id";
        sqlx::query(q)
            .bind(self.code)
            .bind(self.patient_id)
            .bind(self.registered_at)
            .bind(chrono::Local::now())
            .bind(chrono::Local::now())
            .try_map(|item: PgRow| item.try_get("id"))
            .fetch_one(conn)
            .await
    }
}
