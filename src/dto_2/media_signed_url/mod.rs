mod base;
mod create;
mod use_url;

pub use base::*;
pub use create::*;
pub use use_url::*;

use super::PgAsFilter;

pub enum MediaUploadUrlFilter {
    SessionId(String),
    Id(String),
    MediaType(String),
    RequestUrl(String),
    Index(i32),
    Used,
    NotUsed,
}

impl PgAsFilter for MediaUploadUrlFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {
        match self {
            MediaUploadUrlFilter::SessionId(id) => {
                qb.push(" and muu.session_id = ").push_bind(id);
            }
            MediaUploadUrlFilter::Id(id) => {
                qb.push(" and muu.id = ").push_bind(id);
            }
            MediaUploadUrlFilter::MediaType(id) => {
                qb.push(" and muu.media_type = ").push_bind(id);
            }
            MediaUploadUrlFilter::Used => {
                // qb.push(" and muu.used_at is not null");
            }
            MediaUploadUrlFilter::NotUsed => {
                // qb.push(" and muu.used_at is null");
            }
            MediaUploadUrlFilter::RequestUrl(req) => {
                qb.push(" and muu.request_url = ").push_bind(req);
            }
            MediaUploadUrlFilter::Index(id) => {
                qb.push(" and muu.file_index = ").push_bind(id);
            }
        }
    }
}
