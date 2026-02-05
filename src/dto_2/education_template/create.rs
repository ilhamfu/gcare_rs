use sqlx::{postgres::PgRow, Row};

use crate::{
    dto::{EducationMedia, EducationMethod},
    server::state::AppRepo,
};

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

impl EducationTemplateCreateInput {
    pub async fn perform(self, state: &AppRepo) -> Result<i32, sqlx::Error> {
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
            .bind(self.title)
            .bind(self.method)
            .bind(self.other_method)
            .bind(self.media)
            .bind(self.other_media)
            .bind(self.media_code)
            .bind(self.topic)
            .bind(self.description)
            .try_map(|item: PgRow| item.try_get("id"))
            .fetch_one(&state.pool)
            .await
    }
}
