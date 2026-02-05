mod create;
mod exists;

pub use create::*;
pub use exists::*;
use sqlx::PgConnection;

use super::{
    enums::{
        EducationMethod, EducationRecipientEducation, EducationRecipientLanguage,
        EducationRecipientLivingPlace, EducationRecipientRelation, EducationRecipientReligion,
    },
    get_employee_with_department_by_id, try_get_prefix, EmployeeWithDepartment, PrefixedFromRow,
};
pub struct InitialStudy {
    pub medical_checkup_id: i32,
    pub taken_at: chrono::DateTime<chrono::Local>,
    pub educator_id: i32,
    pub recipient_patient: bool,
    pub recipient_relation: EducationRecipientRelation,
    pub recipient_other_relation: Option<String>,
    pub recipient_name: Option<String>,
    pub education_acceptance: bool,
    pub rejection_reason: Option<String>,
    pub education_method: EducationMethod,
    pub other_education_method: Option<String>,
    pub recipient_education: EducationRecipientEducation,
    pub other_recipient_education: Option<String>,
    pub recipient_language_nation: bool,
    pub recipient_language_other: EducationRecipientLanguage,
    pub recipient_language_name: Option<String>,
    pub living_place: EducationRecipientLivingPlace,
    pub other_living_place: Option<String>,
    pub religion: EducationRecipientReligion,
    pub other_religion: Option<String>,
    pub religion_value: String,
    pub literature_ability: String,
    pub need_translator: bool,
    pub need_interpreter: bool,
    pub difficulty: Vec<String>,
    pub requirement: Vec<String>,
}

impl PrefixedFromRow for InitialStudy {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            medical_checkup_id: try_get_prefix(row, prefix, "medical_checkup_id")?,
            taken_at: try_get_prefix(row, prefix, "taken_at")?,
            educator_id: try_get_prefix(row, prefix, "educator_id")?,
            recipient_patient: try_get_prefix(row, prefix, "recipient_patient")?,
            recipient_relation: try_get_prefix(row, prefix, "recipient_relation")?,
            recipient_other_relation: try_get_prefix(row, prefix, "recipient_other_relation")?,
            recipient_name: try_get_prefix(row, prefix, "recipient_name")?,
            education_acceptance: try_get_prefix(row, prefix, "education_acceptance")?,
            rejection_reason: try_get_prefix(row, prefix, "rejection_reason")?,
            education_method: try_get_prefix(row, prefix, "education_method")?,
            other_education_method: try_get_prefix(row, prefix, "other_education_method")?,
            recipient_education: try_get_prefix(row, prefix, "recipient_education")?,
            other_recipient_education: try_get_prefix(row, prefix, "other_recipient_education")?,
            recipient_language_nation: try_get_prefix(row, prefix, "recipient_language_nation")?,
            recipient_language_other: try_get_prefix(row, prefix, "recipient_language_other")?,
            recipient_language_name: try_get_prefix(row, prefix, "recipient_language_name")?,
            living_place: try_get_prefix(row, prefix, "living_place")?,
            other_living_place: try_get_prefix(row, prefix, "other_living_place")?,
            religion: try_get_prefix(row, prefix, "religion")?,
            other_religion: try_get_prefix(row, prefix, "other_religion")?,
            religion_value: try_get_prefix(row, prefix, "religion_value")?,
            literature_ability: try_get_prefix(row, prefix, "literature_ability")?,
            need_translator: try_get_prefix(row, prefix, "need_translator")?,
            need_interpreter: try_get_prefix(row, prefix, "need_interpreter")?,
            difficulty: try_get_prefix(row, prefix, "difficulty")?,
            requirement: try_get_prefix(row, prefix, "requirement")?,
        })
    }
}

pub struct InitialStudyDetail {
    initial_study: InitialStudy,
    pub educator: EmployeeWithDepartment,
}

impl std::ops::Deref for InitialStudyDetail {
    type Target = InitialStudy;
    fn deref(&self) -> &Self::Target {
        &self.initial_study
    }
}

pub async fn get_initial_study_by_medical_checkup_id(
    conn: &mut PgConnection,
    med_check_id: i32,
) -> sqlx::Result<Option<InitialStudyDetail>> {
    let Some(initial_study) = sqlx::query(
        r#"select
            medical_checkup_id as initial_study__medical_checkup_id,
            taken_at as initial_study__taken_at,
            educator_id as initial_study__educator_id,
            recipient_patient as initial_study__recipient_patient,
            recipient_relation as initial_study__recipient_relation,
            recipient_other_relation as initial_study__recipient_other_relation,
            recipient_name as initial_study__recipient_name,
            education_acceptance as initial_study__education_acceptance,
            rejection_reason as initial_study__rejection_reason,
            education_method as initial_study__education_method,
            other_education_method as initial_study__other_education_method,
            recipient_education as initial_study__recipient_education,
            other_recipient_education as initial_study__other_recipient_education,
            recipient_language_nation as initial_study__recipient_language_nation,
            recipient_language_other as initial_study__recipient_language_other,
            recipient_language_name as initial_study__recipient_language_name,
            living_place as initial_study__living_place,
            other_living_place as initial_study__other_living_place,
            religion as initial_study__religion,
            other_religion as initial_study__other_religion,
            religion_value as initial_study__religion_value,
            literature_ability as initial_study__literature_ability,
            need_translator as initial_study__need_translator,
            need_interpreter as initial_study__need_interpreter,
            difficulty as initial_study__difficulty,
            requirement as initial_study__requirement
    from education_initial_study
    where medical_checkup_id=$1"#,
    )
    .bind(med_check_id)
    .try_map(|row| InitialStudy::from_row_prefix(&row, "initial_study"))
    .fetch_optional(&mut *conn)
    .await?
    else {
        return Ok(None);
    };

    let Some(educator) =
        get_employee_with_department_by_id(&mut *conn, initial_study.educator_id).await?
    else {
        return Ok(None);
    };

    Ok(Some(InitialStudyDetail {
        initial_study,
        educator,
    }))
}
