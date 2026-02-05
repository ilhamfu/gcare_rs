use chrono::NaiveDate;
use sqlx::{postgres::PgRow, PgConnection, Row};

use super::PersonSex;

pub struct CreatePersonInput {
    pub identity_number: String,
    pub name: String,
    pub sex: PersonSex,
    pub birthdate: NaiveDate,
}

impl CreatePersonInput {
    pub async fn execute(self, conn: &mut PgConnection) -> Result<i32, sqlx::Error> {
        let q = "insert into person (identity_number,name,sex,birthdate) values ($1,$2,$3,$4) returning id";
        let qu: i32 = sqlx::query(q)
            .bind(&self.identity_number)
            .bind(&self.name)
            .bind(&self.sex)
            .bind(self.birthdate)
            .try_map(|item: PgRow| item.try_get("id"))
            .fetch_one(&mut *conn)
            .await?;
        Ok(qu)
    }
}
