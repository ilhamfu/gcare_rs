mod create_admin;
mod create_from_register;
mod get_insecure;
mod is_username_exists;
mod remove_new_user_status;
mod request_map;
mod set_person;

pub use create_admin::*;
pub use create_from_register::*;
pub use get_insecure::*;
pub use is_username_exists::*;
pub use remove_new_user_status::*;
pub use request_map::*;
pub use set_person::*;

use super::{try_get_prefix, PrefixedFromRow, UtcDateTime};

#[derive(Debug)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub email: String,
    pub created_at: UtcDateTime,
    pub updated_at: UtcDateTime,
    pub person_id: Option<i32>,
}

impl PrefixedFromRow for User {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(row, prefix, "id")?,
            username: try_get_prefix(row, prefix, "username")?,
            email: try_get_prefix(row, prefix, "email")?,
            created_at: try_get_prefix(row, prefix, "created_at")?,
            updated_at: try_get_prefix(row, prefix, "updated_at")?,
            person_id: try_get_prefix(row, prefix, "person_id")?,
        })
    }
}
