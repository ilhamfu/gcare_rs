mod base;
mod create;

pub use base::*;
pub use create::*;

use super::PgAsFilter;

pub(super) mod tables {
    pub const TABLE_NAME: &str = "person";
    pub const ID: &str = "id";
    pub const IDENTITY_NUMBER: &str = "identity_number";
    pub const NAME: &str = "name";
    pub const SEX: &str = "sex";
    pub const BIRTHDATE: &str = "birthdate";
    pub const CREATED_AT: &str = "created_at";
    pub const UPDATED_AT: &str = "updated_at";
}

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "enum_person_sex")]
pub enum PersonSex {
    #[sqlx(rename = "m")]
    Male,
    #[sqlx(rename = "f")]
    Female,
}

pub enum PersonFilter {
    Id(i32),
    IdentityNumber(String),
}

impl PgAsFilter for PersonFilter {
    fn to_filter<'a>(self, qb: &mut sqlx::QueryBuilder<'a, sqlx::Postgres>) {
        match self {
            Self::Id(id) => {
                qb.push(" and psn.id = ").push_bind(id);
            }
            Self::IdentityNumber(id) => {
                qb.push(" and psn.identity_number = ").push_bind(id);
            }
        };
    }
}
