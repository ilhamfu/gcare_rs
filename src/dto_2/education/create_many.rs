use sqlx::Row;

use crate::{dto::EducationRecipientRelation, server::state::AppRepo};

pub struct EducationCreateManyInput {
    pub educator_id: i32,
    pub medical_checkup_id: i32,

    pub taken_at: chrono::DateTime<chrono::Local>,

    pub recipient_patient: bool,
    pub recipient_relation: EducationRecipientRelation,
    pub recipient_other_relation: Option<String>,
    pub recipient_name: Option<String>,

    pub template_id: Vec<i32>,

    pub difficulty: Vec<String>,
    pub requirement: Vec<String>,
}

impl EducationCreateManyInput {
    pub async fn perform(self, state: &AppRepo) -> Result<Vec<i32>, sqlx::Error> {
        let q = r#"insert into mc_education (
            educator_id,
            medical_checkup_id,
            taken_at,
            recipient_patient,
            recipient_relation,
            recipient_other_relation,
            recipient_name,
            difficulty,
            requirement,
            method,
            other_method,
            media,
            other_media,
            media_code,
            topic,
            description
        ) select 
            $1,
            $2,
            $3,
            $4,
            $5,
            $6,
            $7,
            $8,
            $9,
            method,
            other_method,
            media,
            other_media,
            media_code,
            topic,
            description
        from mc_education_template where id = ANY($10)
        returning id
        "#;

        sqlx::query(q)
            .bind(self.educator_id)
            .bind(self.medical_checkup_id)
            .bind(self.taken_at)
            .bind(self.recipient_patient)
            .bind(self.recipient_relation)
            .bind(self.recipient_other_relation)
            .bind(self.recipient_name)
            .bind(self.difficulty)
            .bind(self.requirement)
            .bind(self.template_id)
            .try_map(|item| item.try_get("id"))
            .fetch_all(&state.pool)
            .await
    }
}
