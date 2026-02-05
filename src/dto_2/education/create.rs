use sqlx::Row;

use crate::{
    dto::{EducationMedia, EducationMethod, EducationRecipientRelation},
    server::state::AppRepo,
};

pub struct EducationCreateInput {
    pub educator_id: i32,
    pub medical_checkup_id: i32,

    pub taken_at: chrono::DateTime<chrono::Local>,

    pub recipient_patient: bool,
    pub recipient_relation: EducationRecipientRelation,
    pub recipient_other_relation: Option<String>,
    pub recipient_name: Option<String>,

    pub method: EducationMethod,
    pub other_method: Option<String>,

    pub media: EducationMedia,
    pub other_media: Option<String>,
    pub media_code: Option<String>,

    pub topic: String,
    pub description: String,

    pub difficulty: Vec<String>,
    pub requirement: Vec<String>,
}

impl EducationCreateInput {
    pub async fn perform(self, state: &AppRepo) -> Result<i32, sqlx::Error> {
        let q = r#"insert into mc_education (
            educator_id,
            medical_checkup_id,
            taken_at,
            recipient_patient,
            recipient_relation,
            recipient_other_relation,
            recipient_name,
            method,
            other_method,
            media,
            other_media,
            media_code,
            topic,
            description,
            difficulty,
            requirement
        ) values(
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
            $16
        ) returning id"#;

        sqlx::query(q)
            .bind(self.educator_id)
            .bind(self.medical_checkup_id)
            .bind(self.taken_at)
            .bind(self.recipient_patient)
            .bind(self.recipient_relation)
            .bind(self.recipient_other_relation)
            .bind(self.recipient_name)
            .bind(self.method)
            .bind(self.other_method)
            .bind(self.media)
            .bind(self.other_media)
            .bind(self.media_code)
            .bind(self.topic)
            .bind(self.description)
            .bind(self.difficulty)
            .bind(self.requirement)
            .try_map(|item| item.try_get("id"))
            .fetch_one(&state.pool)
            .await
    }
}
