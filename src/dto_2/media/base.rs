use sqlx::{Acquire, Postgres, QueryBuilder};

use crate::dto::{PgAsFilter, PgFromRow, PgGettable, PgResource, PgSelectable, QbSqlx};

use super::MediaFilter;

pub struct Media {
    pub id: i32,
    pub filename: String,
    pub mime_type: String,
    pub media_type: String,
    pub size: i32,
    pub uri: String,
    pub created_at: chrono::DateTime<chrono::Local>,
    pub updated_at: chrono::DateTime<chrono::Local>,
    pub deleted_at: Option<chrono::DateTime<chrono::Local>>,
    pub expired_at: Option<chrono::DateTime<chrono::Local>>,
}

impl PgResource for Media {
    const TABLE_NAME: &'static str = "media";
    const TABLE_ALIAS: &'static str = "med";
    const COLUMN_PREFIX: &'static str = "media";
}

impl PgSelectable for Media {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;

        vec![
            ID, FILENAME, MIME_TYPE, MEDIA_TYPE, SIZE, URI, EXPIRED_AT, CREATED_AT, UPDATED_AT,
            DELETED_AT,
        ]
    }
}

impl PgFromRow for Media {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            id: Self::get_row(row, column_prefix, ID)?,
            filename: Self::get_row(row, column_prefix, FILENAME)?,
            mime_type: Self::get_row(row, column_prefix, MIME_TYPE)?,
            media_type: Self::get_row(row, column_prefix, MEDIA_TYPE)?,
            size: Self::get_row(row, column_prefix, SIZE)?,
            uri: Self::get_row(row, column_prefix, URI)?,
            created_at: Self::get_row(row, column_prefix, CREATED_AT)?,
            updated_at: Self::get_row(row, column_prefix, UPDATED_AT)?,
            deleted_at: Self::get_row(row, column_prefix, DELETED_AT)?,
            expired_at: Self::get_row(row, column_prefix, EXPIRED_AT)?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for Media {
    type Filter = MediaFilter;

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
