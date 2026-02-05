mod base;
mod create;

pub use base::*;
pub use create::*;

use super::PgAsFilter;

pub(super) mod tables {
    pub const TABLE_NAME: &str = "users";
    pub const ID: &str = "id";
    pub const USERNAME: &str = "username";
    pub const HASHED_PASSWORD: &str = "hashed_password";
    pub const PERSON_ID: &str = "person_id";
    pub const CREATED_AT: &str = "created_at";
    pub const UPDATED_AT: &str = "updated_at";
}

pub enum UserFilter {
    Id(i32),
    Username(String),
}

impl PgAsFilter for UserFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<'_, sqlx::Postgres>) {
        match self {
            UserFilter::Id(ta) => {
                qb.push(" and usr.id = ").push_bind(ta);
            }
            UserFilter::Username(ta) => {
                qb.push(" and usr.username = ").push_bind(ta);
            }
        }
    }
}
