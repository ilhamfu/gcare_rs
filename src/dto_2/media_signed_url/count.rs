use crate::dto::{PgCount, PgResource};

use super::MediaUploadUrlFilter;

pub struct MediaUploadUrlCount;

impl PgResource for MediaUploadUrlCount {
    const TABLE_NAME: &'static str = "media_upload_url";
    const TABLE_ALIAS: &'static str = "muu";
    const COLUMN_PREFIX: &'static str = "med_up_url";
}

#[async_trait::async_trait]
impl PgCount for MediaUploadUrlCount {
    type Filter = MediaUploadUrlFilter;
}
