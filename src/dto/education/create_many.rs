use sqlx::PgConnection;

use crate::dto::{enums::EducationRecipientRelation, UtcDateTime};

#[derive(Default)]
pub struct EducationCreateManyInput {
    pub educator_id: i32,
    pub medical_checkup_id: i32,

    pub taken_at: UtcDateTime,

    pub recipient_patient: bool,
    pub recipient_relation: EducationRecipientRelation,
    pub recipient_other_relation: Option<String>,
    pub recipient_name: Option<String>,

    pub template_ids: Vec<i32>,

    pub difficulty: Vec<String>,
    pub requirement: Vec<String>,
}

pub async fn create_many_education_for_medical_checkup(
    conn: &mut PgConnection,
    med_check: i32,
    input: EducationCreateManyInput,
) -> sqlx::Result<()> {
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
        .bind(input.educator_id)
        .bind(med_check)
        .bind(input.taken_at)
        .bind(input.recipient_patient)
        .bind(input.recipient_relation)
        .bind(input.recipient_other_relation)
        .bind(input.recipient_name)
        .bind(input.difficulty)
        .bind(input.requirement)
        .bind(input.template_ids)
        .execute(conn)
        .await?;
    Ok(())
}
