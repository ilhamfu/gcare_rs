mod base;
mod create;

pub use base::*;
pub use create::*;

use super::PgAsFilter;

pub mod tables {
    pub const TABLE_NAME: &str = "mc_education_template";

    pub const ID: &str = "id";
    pub const TITLE: &str = "title";
    pub const TOPIC: &str = "topic";
    pub const DESCRIPTION: &str = "description";
    pub const METHOD: &str = "method";
    pub const OTHER_METHOD: &str = "other_method";
    pub const MEDIA: &str = "media";
    pub const OTHER_MEDIA: &str = "other_media";
    pub const MEDIA_CODE: &str = "media_code";
}

pub enum EducationTemplateFilter {
    Id(i32),
    TitleLike(Option<String>),
}

impl PgAsFilter for EducationTemplateFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {
        match self {
            EducationTemplateFilter::Id(id) => {
                qb.push(" and edu_tmp.id = ").push_bind(id);
            }
            EducationTemplateFilter::TitleLike(Some(ref name)) => {
                qb.push(" and edu_tmp.title like ")
                    .push_bind(format!("%{name}%"));
            }
            _ => {}
        }
    }
}
