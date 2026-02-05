mod base;
mod create;

pub use base::*;
pub use create::*;

use super::PgAsFilter;

pub(super) mod tables {
    pub const TABLE_NAME: &str = "patient";
    pub const CODE: &str = "code";
    pub const PERSON_ID: &str = "person_id";
    pub const REGISTERED_AT: &str = "registered_at";
    pub const CREATED_AT: &str = "created_at";
    pub const UPDATED_AT: &str = "updated_at";
}

pub enum PatientFilter {
    Id(i32),
    Code(String),
}
impl PgAsFilter for PatientFilter {
    fn to_filter<'a>(self, qb: &mut sqlx::QueryBuilder<'a, sqlx::Postgres>) {
        match self {
            Self::Id(id) => {
                qb.push(" and pat.person_id = ").push_bind(id);
            }
            Self::Code(code) => {
                qb.push(" and pat.code = ").push_bind(code);
            }
        };
    }
}
