mod create;
mod get;
mod get_by_id;
mod mark_used;

pub use create::*;
pub use get::*;
pub use get_by_id::*;
pub use mark_used::*;

use super::{try_get_prefix, PrefixedFromRow};

pub struct MediaUploadUrl {
    pub id: String,
    pub session_id: String,
    pub media_type: String,
    pub media_name: String,

    pub request_url: String,
    pub used_at: Option<chrono::DateTime<chrono::Local>>,
}

impl PrefixedFromRow for MediaUploadUrl {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(row, prefix, "id")?,
            session_id: try_get_prefix(row, prefix, "session_id")?,
            media_type: try_get_prefix(row, prefix, "media_type")?,
            media_name: try_get_prefix(row, prefix, "media_name")?,
            request_url: try_get_prefix(row, prefix, "request_url")?,
            used_at: try_get_prefix(row, prefix, "used_at")?,
        })
    }
}
