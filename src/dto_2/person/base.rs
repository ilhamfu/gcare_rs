use crate::dto::{PgAsFilter, PgResource, QbSqlx};

use super::super::{PgFromRow, PgGettable, PgSelectable};
use super::PersonSex;
use chrono::{DateTime, Local, NaiveDate};
use sqlx::{postgres::PgRow, Row as _};
use sqlx::{Acquire, Postgres, QueryBuilder};

#[derive(Debug)]
pub struct Person {
    pub id: i32,
    pub identity_number: String,
    pub name: String,
    pub sex: PersonSex,
    pub birthdate: NaiveDate,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
}

impl PgResource for Person {
    const TABLE_NAME: &'static str = super::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "psn";
    const COLUMN_PREFIX: &'static str = "person";
}

impl PgSelectable for Person {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;
        vec![
            ID,
            IDENTITY_NUMBER,
            NAME,
            SEX,
            BIRTHDATE,
            CREATED_AT,
            UPDATED_AT,
        ]
    }
}

impl PgFromRow for Person {
    fn from_row_base<'b>(row: &'b PgRow, column_prefix: &'b str) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            id: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            identity_number: row.try_get(format!("{column_prefix}__{IDENTITY_NUMBER}").as_str())?,
            name: row.try_get(format!("{column_prefix}__{NAME}").as_str())?,
            sex: row.try_get(format!("{column_prefix}__{SEX}").as_str())?,
            birthdate: row.try_get(format!("{column_prefix}__{BIRTHDATE}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for Person {
    type Filter = super::PersonFilter;
    async fn get_one<'a, 'c, A, I>(ext: A, filters: I) -> Result<Self, sqlx::Error>
    where
        A: 'c + Acquire<'a, Database = Postgres> + Send + Sync,
        I: IntoIterator<Item = Self::Filter> + Send + Sync,
    {
        let mut conn = ext.acquire().await?;

        let mut query = QueryBuilder::select::<Self>();

        query.push(" where true ");
        for filter in filters {
            filter.to_filter(&mut query);
        }

        query
            .build()
            .try_map(|row: PgRow| Self::from_row(&row))
            .fetch_one(&mut *conn)
            .await
    }
}
