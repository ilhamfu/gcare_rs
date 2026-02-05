use sqlx::PgConnection;

use crate::{
    dto::enums::{
        EducationMethod, EducationRecipientEducation, EducationRecipientLanguage,
        EducationRecipientLivingPlace, EducationRecipientRelation, EducationRecipientReligion,
    },
    server::RouteResult,
};

#[derive(Debug, Default)]
pub struct InitialStudyCreateInput {
    pub medical_checkup_id: i32,
    pub educator_id: i32,
    pub taken_at: chrono::DateTime<chrono::Local>,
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

pub async fn create_initial_study_for_medical_checkup(
    conn: &mut PgConnection,
    medical_checkup_id: i32,
    input: InitialStudyCreateInput,
) -> RouteResult<()> {
    let q = r#"insert into education_initial_study (
            medical_checkup_id,
            educator_id,
            taken_at,
            recipient_patient,
            recipient_relation,
            recipient_other_relation,
            recipient_name,
            education_acceptance,
            rejection_reason,
            education_method,
            other_education_method,
            recipient_education,
            other_recipient_education,
            recipient_language_nation,
            recipient_language_other,
            recipient_language_name,
            living_place,
            other_living_place,
            religion,
            other_religion,
            religion_value,
            literature_ability,
            need_translator,
            need_interpreter,
            difficulty,
            requirement
        ) values (
            $1,
            $2,
            $3,
            $4,
            $5,
            $6,
            $7,
            $8,
            $9,
            $10,
            $11,
            $12,
            $13,
            $14,
            $15,
            $16,
            $17,
            $18,
            $19,
            $20,
            $21,
            $22,
            $23,
            $24,
            $25,
            $26
        ) returning medical_checkup_id"#;

    sqlx::query(q)
        .bind(medical_checkup_id)
        .bind(input.educator_id)
        .bind(input.taken_at)
        .bind(input.recipient_patient)
        .bind(input.recipient_relation)
        .bind(input.recipient_other_relation)
        .bind(input.recipient_name)
        .bind(input.education_acceptance)
        .bind(input.rejection_reason)
        .bind(input.education_method)
        .bind(input.other_education_method)
        .bind(input.recipient_education)
        .bind(input.other_recipient_education)
        .bind(input.recipient_language_nation)
        .bind(input.recipient_language_other)
        .bind(input.recipient_language_name)
        .bind(input.living_place)
        .bind(input.other_living_place)
        .bind(input.religion)
        .bind(input.other_religion)
        .bind(input.religion_value)
        .bind(input.literature_ability)
        .bind(input.need_translator)
        .bind(input.need_interpreter)
        .bind(input.difficulty)
        .bind(input.requirement)
        .execute(conn)
        .await?;

    Ok(())
}
