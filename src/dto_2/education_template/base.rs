use sqlx::{Acquire, Postgres, QueryBuilder};

use crate::dto::{
    EducationMedia, EducationMethod, PgAsFilter, PgFromRow, PgGettable, PgGettableMany, PgResource,
    PgSelectable, QbSqlx,
};

use super::EducationTemplateFilter;

#[derive(Debug)]
pub struct EducationTemplate {
    pub id: i32,
    pub title: String,
    pub topic: String,
    pub description: String,
    pub method: EducationMethod,
    pub other_method: Option<String>,
    pub media: EducationMedia,
    pub other_media: Option<String>,
    pub media_code: Option<String>,
}

impl PgResource for EducationTemplate {
    const TABLE_NAME: &'static str = super::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "edu_tmp";
    const COLUMN_PREFIX: &'static str = "education_template";
}

impl PgSelectable for EducationTemplate {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;
        vec![
            ID,
            TITLE,
            TOPIC,
            DESCRIPTION,
            METHOD,
            OTHER_METHOD,
            MEDIA,
            OTHER_MEDIA,
            MEDIA_CODE,
        ]
    }
}

impl PgFromRow for EducationTemplate {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            id: Self::get_row(row, column_prefix, ID)?,
            title: Self::get_row(row, column_prefix, TITLE)?,
            topic: Self::get_row(row, column_prefix, TOPIC)?,
            description: Self::get_row(row, column_prefix, DESCRIPTION)?,
            method: Self::get_row(row, column_prefix, METHOD)?,
            other_method: Self::get_row(row, column_prefix, OTHER_METHOD)?,
            media: Self::get_row(row, column_prefix, MEDIA)?,
            other_media: Self::get_row(row, column_prefix, OTHER_MEDIA)?,
            media_code: Self::get_row(row, column_prefix, MEDIA_CODE)?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for EducationTemplate {
    type Filter = EducationTemplateFilter;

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
impl PgGettableMany for EducationTemplate {
    type Order = ();
    async fn get_many<'a, 'c, A, I>(
        ext: A,
        filters: I,
        limit: i32,
        offest: i32,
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
