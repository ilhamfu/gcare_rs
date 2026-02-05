use super::{
    enums::{EducationMedia, EducationMethod},
    try_get_prefix, PrefixedFromRow,
};

mod create;
mod get;
mod get_all;
pub use create::*;
pub use get::*;
pub use get_all::*;

pub struct EducationTemplate {
    pub id: i32,
    pub title: String,
    pub method: EducationMethod,
    pub other_method: Option<String>,
    pub topic: String,
    pub description: String,
    pub media: EducationMedia,
    pub other_media: Option<String>,
    pub media_code: Option<String>,
}

impl PrefixedFromRow for EducationTemplate {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(row, prefix, "id")?,
            title: try_get_prefix(row, prefix, "title")?,
            method: try_get_prefix(row, prefix, "method")?,
            other_method: try_get_prefix(row, prefix, "other_method")?,
            topic: try_get_prefix(row, prefix, "topic")?,
            description: try_get_prefix(row, prefix, "description")?,
            media: try_get_prefix(row, prefix, "media")?,
            other_media: try_get_prefix(row, prefix, "other_media")?,
            media_code: try_get_prefix(row, prefix, "media_code")?,
        })
    }
}
