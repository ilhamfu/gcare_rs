mod base;
mod create;
pub use base::*;
pub use create::*;

use super::PgAsFilter;
mod tables {
    pub static TABLE_NAME: &str = "medical_checkup";
    pub static ID: &str = "id";
    pub static CODE: &str = "code";
    pub static PATIENT_ID: &str = "patient_id";
    pub static REGISTERED_AT: &str = "registered_at";
    pub static CREATED_AT: &str = "created_at";
    pub static UPDATED_AT: &str = "updated_at";
}

pub enum MedicalCheckupFilter {
    Code(String),
    Id(i32),
}

impl PgAsFilter for MedicalCheckupFilter {
    fn to_filter<'b>(self, qb: &mut sqlx::QueryBuilder<'b, sqlx::Postgres>) {
        match self {
            Self::Code(data) => {
                qb.push(" and mc.code = ").push_bind(data.to_owned());
            }
            Self::Id(id) => {
                qb.push(" and mc.id = ").push_bind(id);
            }
        }
    }
}
