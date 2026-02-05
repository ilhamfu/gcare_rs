use sqlx::{postgres::PgRow, PgConnection, Row};

use crate::dto::enums::{EducationMedia, EducationMethod};

#[derive(Default)]
pub struct EducationTemplateCreateInput {
    pub title: String,
    pub topic: String,
    pub description: String,
    pub method: EducationMethod,
    pub other_method: Option<String>,
    pub media: EducationMedia,
    pub other_media: Option<String>,
    pub media_code: Option<String>,
}

pub async fn create_education_template(
    conn: &mut PgConnection,
    input: EducationTemplateCreateInput,
) -> sqlx::Result<i32> {
    let q = r#"insert into mc_education_template (
            title,
            method,
            other_method,
            media,
            other_media,
            media_code,
            topic,
            description
        ) values(
            $1,
            $2,
            $3,
            $4,
            $5,
            $6,
            $7,
            $8
        ) returning id"#;

    sqlx::query(q)
        .bind(input.title)
        .bind(input.method)
        .bind(input.other_method)
        .bind(input.media)
        .bind(input.other_media)
        .bind(input.media_code)
        .bind(input.topic)
        .bind(input.description)
        .try_map(|item: PgRow| item.try_get("id"))
        .fetch_one(conn)
        .await
}
