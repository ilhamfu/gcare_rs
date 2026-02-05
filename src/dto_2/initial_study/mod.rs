mod base;
mod create;
mod exists;
pub use base::*;
pub use create::*;
pub use exists::*;

use super::PgAsFilter;

pub(super) mod tables {

    pub const TABLE_NAME: &str = "education_initial_study";
    pub const MEDICAL_CHECKUP_ID: &str = "medical_checkup_id";
    pub const TAKEN_AT: &str = "taken_at";
    pub const EDUCATOR_ID: &str = "educator_id";
    pub const RECIPIENT_PATIENT: &str = "recipient_patient";
    pub const RECIPIENT_RELATION: &str = "recipient_relation";
    pub const RECIPIENT_OTHER_RELATION: &str = "recipient_other_relation";
    pub const RECIPIENT_NAME: &str = "recipient_name";
    pub const EDUCATION_ACCEPTANCE: &str = "education_acceptance";
    pub const REJECTION_REASON: &str = "rejection_reason";
    pub const EDUCATION_METHOD: &str = "education_method";
    pub const OTHER_EDUCATION_METHOD: &str = "other_education_method";
    pub const RECIPIENT_EDUCATION: &str = "recipient_education";
    pub const OTHER_RECIPIENT_EDUCATION: &str = "other_recipient_education";
    pub const RECIPIENT_LANGUAGE_NATION: &str = "recipient_language_nation";
    pub const RECIPIENT_LANGUAGE_OTHER: &str = "recipient_language_other";
    pub const RECIPIENT_LANGUAGE_NAME: &str = "recipient_language_name";
    pub const LIVING_PLACE: &str = "living_place";
    pub const OTHER_LIVING_PLACE: &str = "other_living_place";
    pub const RELIGION: &str = "religion";
    pub const OTHER_RELIGION: &str = "other_religion";
    pub const RELIGION_VALUE: &str = "religion_value";
    pub const LITERATURE_ABILITY: &str = "literature_ability";
    pub const NEED_TRANSLATOR: &str = "need_translator";
    pub const NEED_INTERPRETER: &str = "need_interpreter";
    pub const DIFFICULTY: &str = "difficulty";
    pub const REQUIREMENT: &str = "requirement";
}

pub enum InitialStudyFilter {
    MedicalCheckupId(i32),
}

impl PgAsFilter for InitialStudyFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {
        match self {
            InitialStudyFilter::MedicalCheckupId(id) => {
                qb.push(" and insd.medical_checkup_id = ").push_bind(id);
            }
        }
    }
}
