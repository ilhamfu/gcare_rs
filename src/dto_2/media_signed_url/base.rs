use sqlx::{Acquire, Postgres, QueryBuilder};

use crate::dto::{
    PgAsFilter, PgFromRow, PgGettable, PgGettableMany, PgResource, PgSelectable, QbSqlx,
};

use super::MediaUploadUrlFilter;

pub struct MediaUploadUrl {
    pub session: String,
    pub id: String,
    pub media_type: String,
    pub used_at: Option<chrono::DateTime<chrono::Local>>,
}

impl PgResource for MediaUploadUrl {
    const TABLE_NAME: &'static str = "media_upload_url";
    const TABLE_ALIAS: &'static str = "muu";
    const COLUMN_PREFIX: &'static str = "med_up_url";
}

impl PgSelectable for MediaUploadUrl {
    fn get_columns() -> Vec<&'static str> {
        vec!["session_id", "id", "media_type", "used_at"]
    }
}

impl PgFromRow for MediaUploadUrl {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        Ok(Self {
            session: Self::get_row(row, column_prefix, "session_id")?,
            id: Self::get_row(row, column_prefix, "id")?,
            media_type: Self::get_row(row, column_prefix, "media_type")?,
            used_at: Self::get_row(row, column_prefix, "used_at")?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for MediaUploadUrl {
    type Filter = MediaUploadUrlFilter;
    async fn get_one<'a, 'c, A, I>(ext: A, filters: I) -> Result<Self, sqlx::Error>
    where
        A: 'c + Acquire<'a, Database = Postgres> + Send + Sync,
        I: IntoIterator<Item = Self::Filter> + Send + Sync,
    {
        let mut conn = ext.acquire().await?;

        let mut query = QueryBuilder::select::<Self>();
        query.push(" where true");

        for filter in filters {
            filter.to_filter(&mut query);
        }

        query
            .build()
            .try_map(|row| Self::from_row(&row))
            .fetch_one(&mut *conn)
            .await
    }
}

#[async_trait::async_trait]
impl PgGettableMany for MediaUploadUrl {
    type Order = ();

    async fn get_many<'a, 'c, A, I>(
        ext: A,
        filters: I,
        limit: i32,
        offset: i32,
        order: (),
    ) -> Result<Vec<Self>, sqlx::Error>
    where
        A: 'c + Acquire<'a, Database = Postgres> + Send + Sync,
        I: IntoIterator<Item = Self::Filter> + Send + Sync,
    {
        let mut conn = ext.acquire().await?;

        let mut query = QueryBuilder::select::<Self>();
        query.push(" where true");

        for filter in filters {
            filter.to_filter(&mut query);
        }

        query
            .build()
            .try_map(|row| Self::from_row(&row))
            .fetch_all(&mut *conn)
            .await
    }
}
