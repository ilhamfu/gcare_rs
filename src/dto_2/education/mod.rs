mod base;
mod create;
mod create_many;
mod delete;
mod verify;

pub use base::*;
pub use create::*;
pub use create_many::*;
pub use delete::*;
pub use verify::*;

use super::PgAsFilter;

pub mod tables {
    pub const TABLE_NAME: &str = "mc_education";
    pub const ID: &str = "id";
    pub const TAKEN_AT: &str = "taken_at";
    pub const MEDICAL_CHECKUP_ID: &str = "medical_checkup_id";
    pub const EDUCATOR_ID: &str = "educator_id";
    pub const RECIPIENT_PATIENT: &str = "recipient_patient";
    pub const RECIPIENT_RELATION: &str = "recipient_relation";
    pub const RECIPIENT_OTHER_RELATION: &str = "recipient_other_relation";
    pub const RECIPIENT_NAME: &str = "recipient_name";
    pub const METHOD: &str = "method";
    pub const OTHER_METHOD: &str = "other_method";
    pub const TOPIC: &str = "topic";
    pub const DESCRIPTION: &str = "description";
    pub const MEDIA: &str = "media";
    pub const OTHER_MEDIA: &str = "other_media";
    pub const MEDIA_CODE: &str = "media_code";
    pub const DIFFICULTY: &str = "difficulty";
    pub const REQUIREMENT: &str = "requirement";
    pub const VERIFIED_BY_ID: &str = "verified_by_id";
    pub const VERIFIED_AT: &str = "verified_at";
}

pub enum EducationFilter {
    MedicalCheckupId(i32),
    Verified,
    NotVerified,
    VerifyStatus(Option<bool>),
}

impl PgAsFilter for EducationFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {
        match self {
            EducationFilter::MedicalCheckupId(id) => {
                qb.push(" and medical_checkup_id = ").push_bind(id);
            }
            EducationFilter::Verified | EducationFilter::VerifyStatus(Some(true)) => {
                qb.push(" and verified_by_id is not null");
            }
            EducationFilter::NotVerified | EducationFilter::VerifyStatus(Some(false)) => {
                qb.push(" and verified_by_id is null");
            }
            _ => {}
        }
    }
}
