mod base;
pub use base::*;

use async_trait::async_trait;
use sqlx::{postgres::PgRow, Acquire, Postgres, QueryBuilder, Row};

use super::{PgAsFilter, PgFromRow, PgGettable, PgGettableMany, PgResource, PgSelectable, QbSqlx};

#[derive(Debug)]
pub struct Department {
    pub id: i32,
    pub name: String,
    pub code: String,
    // pub created_at: chrono::DateTime<chrono::Local>,
    // pub updated_at: chrono::DateTime<chrono::Local>,
}

pub(super) mod tables {
    pub const TABLE_NAME: &str = "department";
    pub const ID: &str = "id";
    pub const NAME: &str = "name";
    pub const CODE: &str = "code";
    // pub static CREATED_AT: &str = "created_at";
    // pub static UPDATED_AT: &str = "updated_at";
}

impl PgResource for Department {
    const TABLE_NAME: &'static str = tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "dep";
    const COLUMN_PREFIX: &'static str = "department";
}

impl PgSelectable for Department {
    fn get_columns() -> Vec<&'static str> {
        pub use tables::*;

        vec![
            ID, NAME, CODE,
            // CREATED_AT, UPDATED_AT
        ]
    }
}

impl PgFromRow for Department {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        pub use tables::*;
        Ok(Self {
            id: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            name: row.try_get(format!("{column_prefix}__{NAME}").as_str())?,
            code: row.try_get(format!("{column_prefix}__{CODE}").as_str())?,
            // created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            // updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for Department {
    type Filter = ();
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

#[async_trait::async_trait]
impl PgGettableMany for Department {
    type Order = ();
    async fn get_many<'a, 'c, A, I>(
        ext: A,
        filters: I,
        limit: i32,
        offset: i32,
        order: Self::Order,
    ) -> Result<Vec<Self>, sqlx::Error>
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
            .fetch_all(&mut *conn)
            .await
    }
}
