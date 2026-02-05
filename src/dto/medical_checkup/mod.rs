use sqlx::PgConnection;

use super::{try_get_prefix, Patient, Person, PrefixedFromRow, UtcDateTime};

mod create;
mod get_id_by_code;

pub use create::*;
pub use get_id_by_code::*;

pub struct MedicalCheckup {
    pub id: i32,
    pub code: String,
    pub patient_id: i32,
    pub registered_at: UtcDateTime,
    pub created_at: UtcDateTime,
    pub upadted_at: UtcDateTime,
}

pub struct PatientWithPerson {
    patient: Patient,
    pub person: Person,
}

impl std::ops::Deref for PatientWithPerson {
    type Target = Patient;
    fn deref(&self) -> &Self::Target {
        &self.patient
    }
}

pub struct MedicalCheckupWithPatien {
    medical_checkup: MedicalCheckup,
    pub patient: PatientWithPerson,
}

impl std::ops::Deref for MedicalCheckupWithPatien {
    type Target = MedicalCheckup;
    fn deref(&self) -> &Self::Target {
        &self.medical_checkup
    }
}

impl PrefixedFromRow for MedicalCheckup {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(row, prefix, "id")?,
            code: try_get_prefix(row, prefix, "code")?,
            patient_id: try_get_prefix(row, prefix, "patient_id")?,
            registered_at: try_get_prefix(row, prefix, "registered_at")?,
            created_at: try_get_prefix(row, prefix, "created_at")?,
            upadted_at: try_get_prefix(row, prefix, "updated_at")?,
        })
    }
}

pub async fn get_medical_checkup_with_patient_by_code(
    conn: &mut PgConnection,
    code: &str,
) -> sqlx::Result<Option<MedicalCheckupWithPatien>> {
    sqlx::query(
        r#"select
            mc.id as medical_checkup__id,
            mc.code as medical_checkup__code,
            mc.patient_id as medical_checkup__patient_id,
            mc.registered_at as medical_checkup__registered_at,
            mc.created_at as medical_checkup__created_at,
            mc.updated_at as medical_checkup__updated_at,

            pat.person_id as patient__person_id,
            pat.code as patient__code,
            pat.registered_at as patient__registered_at,
            pat.created_at as patient__created_at,
            pat.updated_at as patient__updated_at,

            psn.id as person__id,
            psn.identity_number as person__identity_number,
            psn.name as person__name,
            psn.sex as person__sex,
            psn.birthdate as person__birthdate
        from medical_checkup mc 
        inner join patient pat on pat.person_id = mc.patient_id
        inner join person psn on psn.id = pat.person_id
        where mc.code = $1"#,
    )
    .bind(code)
    .try_map(|row| {
        Ok(MedicalCheckupWithPatien {
            medical_checkup: MedicalCheckup::from_row_prefix(&row, "medical_checkup")?,
            patient: PatientWithPerson {
                patient: Patient::from_row_prefix(&row, "patient")?,
                person: Person::from_row_prefix(&row, "person")?,
            },
        })
    })
    .fetch_optional(conn)
    .await
}

pub async fn get_medical_checkup_with_patient_by_id(
    conn: &mut PgConnection,
    id: i32,
) -> sqlx::Result<Option<MedicalCheckupWithPatien>> {
    sqlx::query(
        r#"select
            mc.id as medical_checkup__id,
            mc.code as medical_checkup__code,
            mc.patient_id as medical_checkup__patient_id,
            mc.registered_at as medical_checkup__registered_at,
            mc.created_at as medical_checkup__created_at,
            mc.updated_at as medical_checkup__updated_at,

            pat.person_id as patient__person_id,
            pat.code as patient__code,
            pat.registered_at as patient__registered_at,
            pat.created_at as patient__created_at,
            pat.updated_at as patient__updated_at,

            psn.id as person__id,
            psn.identity_number as person__identity_number,
            psn.name as person__name,
            psn.sex as person__sex,
            psn.birthdate as person__birthdate 
        from medical_checkup mc 
        inner join patient pat on pat.person_id = mc.patient_id
        inner join person psn on psn.id = pat.person_id
        where mc.id = $1"#,
    )
    .bind(id)
    .try_map(|row| {
        Ok(MedicalCheckupWithPatien {
            medical_checkup: MedicalCheckup::from_row_prefix(&row, "medical_checkup")?,
            patient: PatientWithPerson {
                patient: Patient::from_row_prefix(&row, "patient")?,
                person: Person::from_row_prefix(&row, "person")?,
            },
        })
    })
    .fetch_optional(conn)
    .await
}
