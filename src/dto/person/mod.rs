use chrono::NaiveDate;
use sqlx::PgConnection;

use super::{try_get_prefix, PrefixedFromRow};

mod create;
pub use create::*;

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "enum_person_sex")]
pub enum PersonSex {
    #[sqlx(rename = "m")]
    Male,
    #[sqlx(rename = "f")]
    Female,
}

#[derive(Debug)]
pub struct Person {
    pub id: i32,

    pub identity_number: String,
    pub name: String,
    pub sex: PersonSex,
    pub birthdate: NaiveDate,
}

impl PrefixedFromRow for Person {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(row, prefix, "id")?,
            identity_number: try_get_prefix(row, prefix, "identity_number")?,
            name: try_get_prefix(row, prefix, "name")?,
            sex: try_get_prefix(row, prefix, "sex")?,
            birthdate: try_get_prefix(row, prefix, "birthdate")?,
        })
    }
}

pub async fn get_person_by_identity_number(
    conn: &mut PgConnection,
    identity_number: &str,
) -> sqlx::Result<Option<Person>> {
    sqlx::query(
        r#"
        select 
            psn.id as person__id,
            psn.identity_number as person__identity_number,
            psn.name as person__name,
            psn.sex as person__sex,
            psn.birthdate as person__birthdate
        from person psn
        where identity_number = $1
    "#,
    )
    .bind(identity_number)
    .try_map(|row| Person::from_row_prefix(&row, "person"))
    .fetch_optional(conn)
    .await
}
