use chrono::{DateTime, Local};
use sqlx::{Acquire, Postgres, QueryBuilder, Row};

use crate::dto::{PgResource, QbSqlx};

use super::{
    super::{Person, PgAsFilter, PgFromRow, PgGettable, PgSelectable},
    PatientFilter,
};

#[derive(Debug)]
pub struct Patient<PersonType> {
    pub person: PersonType,
    pub code: String,
    pub registered_at: Option<DateTime<Local>>,

    pub created_at: DateTime<Local>,
    pub updated_at: Option<DateTime<Local>>,
}

impl<T> PgResource for Patient<T> {
    const TABLE_ALIAS: &'static str = "pat";
    const COLUMN_PREFIX: &'static str = "patient";
    const TABLE_NAME: &'static str = super::tables::TABLE_NAME;
}

impl PgSelectable for Patient<i32> {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;
        vec![CODE, PERSON_ID, REGISTERED_AT, CREATED_AT, UPDATED_AT]
    }
}

impl PgFromRow for Patient<i32> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            person: row.try_get(format!("{column_prefix}__{PERSON_ID}").as_str())?,
            code: row.try_get(format!("{column_prefix}__{CODE}").as_str())?,
            registered_at: row.try_get(format!("{column_prefix}__{REGISTERED_AT}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
        })
    }
}

impl PgSelectable for Patient<Person> {
    fn get_columns() -> Vec<&'static str> {
        Patient::<i32>::get_columns()
    }
    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: FnOnce(&'b str) -> String,
        Fp: FnOnce(&'b str) -> String,
    {
        Person::push_nest(qb, alias("psn"), prefix("person"));
    }

    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {
        Person::join(
            qb,
            crate::dto::PgJoinType::Inner,
            "psn",
            &table_alias,
            |left, right| format!("{left}.id = {right}.person_id"),
        );
    }
}

#[async_trait::async_trait]
impl PgGettable for Patient<i32> {
    type Filter = PatientFilter;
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

impl PgFromRow for Patient<Person> {
    fn from_row_base<'a, 'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            person: Person::from_row_nest(row, column_prefix, "person")?,
            code: row.try_get(format!("{column_prefix}__{CODE}").as_str())?,
            registered_at: row.try_get(format!("{column_prefix}__{REGISTERED_AT}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for Patient<Person> {
    type Filter = PatientFilter;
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
