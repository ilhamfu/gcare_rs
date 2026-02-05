mod base;
mod create;
mod mark_permanent;
pub use base::*;
pub use create::*;
pub use mark_permanent::*;

use super::PgAsFilter;

pub mod tables {
    pub const ID: &str = "id";
    pub const FILENAME: &str = "filename";
    pub const MIME_TYPE: &str = "mime_type";
    pub const SIZE: &str = "size";

    pub const URI: &str = "uri";

    pub const EXPIRED_AT: &str = "expired_at";
    pub const MEDIA_TYPE: &str = "media_type";

    pub const CREATED_AT: &str = "created_at";
    pub const UPDATED_AT: &str = "updated_at";
    pub const DELETED_AT: &str = "deleted_at";
}

pub enum MediaFilter {
    Id(i32),
    NotExpired,
}

impl PgAsFilter for MediaFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {
        match self {
            MediaFilter::Id(id) => {
                qb.push(" and med.id = ").push(id);
            }
            MediaFilter::NotExpired => {
                qb.push(" and med.expired_at > NOW() ");
            }
        }
    }
}
