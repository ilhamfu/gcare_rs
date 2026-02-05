mod create;
mod create_many;
mod delete;
mod get_for_list;
mod validate_by_ids;
mod verify;

pub use create::*;
pub use create_many::*;
pub use delete::*;
pub use get_for_list::*;
pub use validate_by_ids::*;
pub use verify::*;

use super::{
    enums::{EducationMedia, EducationMethod, EducationRecipientRelation},
    try_get_prefix, PrefixedFromRow, UtcDateTime,
};

pub struct Education {
    pub id: i32,
    pub taken_at: UtcDateTime,
    pub medical_checkup_id: i32,
    pub educator_id: i32,
    pub recipient_patient: bool,
    pub recipient_relation: EducationRecipientRelation,
    pub recipient_other_relation: Option<String>,
    pub recipient_name: Option<String>,
    pub method: EducationMethod,
    pub other_method: Option<String>,
    pub topic: String,
    pub description: String,
    pub media: EducationMedia,
    pub other_media: Option<String>,
    pub media_code: Option<String>,
    pub difficulty: Vec<String>,
    pub requirement: Vec<String>,
    pub verified_by_id: Option<i32>,
    pub verified_at: Option<UtcDateTime>,
    pub signature_media_id: Option<i32>,
}

impl PrefixedFromRow for Education {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(row, prefix, "id")?,
            taken_at: try_get_prefix(row, prefix, "taken_at")?,
            medical_checkup_id: try_get_prefix(row, prefix, "medical_checkup_id")?,
            educator_id: try_get_prefix(row, prefix, "educator_id")?,
            recipient_patient: try_get_prefix(row, prefix, "recipient_patient")?,
            recipient_relation: try_get_prefix(row, prefix, "recipient_relation")?,
            recipient_other_relation: try_get_prefix(row, prefix, "recipient_other_relation")?,
            recipient_name: try_get_prefix(row, prefix, "recipient_name")?,
            method: try_get_prefix(row, prefix, "method")?,
            other_method: try_get_prefix(row, prefix, "other_method")?,
            topic: try_get_prefix(row, prefix, "topic")?,
            description: try_get_prefix(row, prefix, "description")?,
            media: try_get_prefix(row, prefix, "media")?,
            other_media: try_get_prefix(row, prefix, "other_media")?,
            media_code: try_get_prefix(row, prefix, "media_code")?,
            difficulty: try_get_prefix(row, prefix, "difficulty")?,
            requirement: try_get_prefix(row, prefix, "requirement")?,
            verified_by_id: try_get_prefix(row, prefix, "verified_by_id")?,
            verified_at: try_get_prefix(row, prefix, "verified_at")?,
            signature_media_id: try_get_prefix(row, prefix, "signature_media_id")?,
        })
    }
}
