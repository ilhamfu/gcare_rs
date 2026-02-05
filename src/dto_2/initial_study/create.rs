use std::convert::Infallible;

use sqlx::{postgres::PgRow, Row};

use crate::{
    dto::{
        EducationMethod, EducationRecipientEducation, EducationRecipientLanguage,
        EducationRecipientLivingPlace, EducationRecipientRelation, EducationRecipientReligion,
    },
    server::state::AppRepo,
};

#[derive(Debug)]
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

impl InitialStudyCreateInput {
    pub async fn perform(self, repo: &AppRepo) -> Result<i32, Infallible> {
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

        let q = sqlx::query(q)
            .bind(self.medical_checkup_id)
            .bind(self.educator_id)
            .bind(self.taken_at)
            .bind(self.recipient_patient)
            .bind(self.recipient_relation)
            .bind(self.recipient_other_relation)
            .bind(self.recipient_name)
            .bind(self.education_acceptance)
            .bind(self.rejection_reason)
            .bind(self.education_method)
            .bind(self.other_education_method)
            .bind(self.recipient_education)
            .bind(self.other_recipient_education)
            .bind(self.recipient_language_nation)
            .bind(self.recipient_language_other)
            .bind(self.recipient_language_name)
            .bind(self.living_place)
            .bind(self.other_living_place)
            .bind(self.religion)
            .bind(self.other_religion)
            .bind(self.religion_value)
            .bind(self.literature_ability)
            .bind(self.need_translator)
            .bind(self.need_interpreter)
            .bind(self.difficulty)
            .bind(self.requirement)
            .try_map(|row: PgRow| row.try_get("medical_checkup_id"))
            .fetch_one(&repo.pool)
            .await
            .unwrap();
        Ok(q)
    }
}
