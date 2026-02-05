mod create;
mod get;
mod is_exists;

pub use create::*;
pub use get::*;
pub use is_exists::*;

use super::{try_get_prefix, PrefixedFromRow, UtcDateTime};

#[derive(Default)]
pub struct TempMedia {
    pub id: i32,
    pub filename: String,
    pub mime_type: String,
    pub media_type: String,
    pub size: i32,
    pub uri: String,
    pub created_at: UtcDateTime,
    pub updated_at: UtcDateTime,
    pub deleted_at: Option<UtcDateTime>,
    pub expired_at: Option<UtcDateTime>,
}

impl PrefixedFromRow for TempMedia {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(row, prefix, "id")?,
            filename: try_get_prefix(row, prefix, "filename")?,
            mime_type: try_get_prefix(row, prefix, "mime_type")?,
            media_type: try_get_prefix(row, prefix, "media_type")?,
            size: try_get_prefix(row, prefix, "size")?,
            uri: try_get_prefix(row, prefix, "uri")?,
            created_at: try_get_prefix(row, prefix, "created_at")?,
            updated_at: try_get_prefix(row, prefix, "updated_at")?,
            deleted_at: try_get_prefix(row, prefix, "deleted_at")?,
            expired_at: try_get_prefix(row, prefix, "expired_at")?,
        })
    }
}
