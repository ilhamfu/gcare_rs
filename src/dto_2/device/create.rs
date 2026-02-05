use sqlx::{postgres::PgRow, Row};

pub struct CreateDeviceInput {
    pub id: String,
    pub name: Option<String>,
    pub user_agent: String,
    pub ip_address: Option<String>,
}

impl CreateDeviceInput {
    pub async fn create(self, conn: &mut sqlx::PgConnection) -> Result<String, sqlx::Error> {
        let data =
            "insert into devices(id,name,user_agent,ip_address) values ($1,$2,$3,$4) returning id";

        sqlx::query(data)
            .bind(self.id)
            .bind(self.name)
            .bind(self.user_agent)
            .bind(self.ip_address)
            .try_map(|item: PgRow| item.try_get("id"))
            .fetch_one(conn)
            .await
    }
}
