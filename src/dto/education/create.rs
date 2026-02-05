use sqlx::PgConnection;

use crate::dto::{
    enums::{EducationMedia, EducationMethod, EducationRecipientRelation},
    UtcDateTime,
};

#[derive(Default)]
pub struct EducationCreateInput {
    pub educator_id: i32,
    pub medical_checkup_id: i32,

    pub taken_at: UtcDateTime,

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

pub async fn create_education_for_medical_checkup(
    conn: &mut PgConnection,
    med_check: i32,
    input: EducationCreateInput,
) -> sqlx::Result<()> {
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
        .bind(input.educator_id)
        .bind(med_check)
        .bind(input.taken_at)
        .bind(input.recipient_patient)
        .bind(input.recipient_relation)
        .bind(input.recipient_other_relation)
        .bind(input.recipient_name)
        .bind(input.method)
        .bind(input.other_method)
        .bind(input.media)
        .bind(input.other_media)
        .bind(input.media_code)
        .bind(input.topic)
        .bind(input.description)
        .bind(input.difficulty)
        .bind(input.requirement)
        .execute(conn)
        .await?;
    Ok(())
}
