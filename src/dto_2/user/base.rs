use chrono::{DateTime, Local};
use sqlx::{Acquire, Postgres, QueryBuilder, Row};

use crate::dto::{Person, PgAsFilter, PgFromRow, PgGettable, PgResource, PgSelectable, QbSqlx};

use super::UserFilter;

#[derive(Debug)]
pub struct User<PersonType> {
    pub id: i32,
    pub username: String,
    pub hashed_password: String,
    pub person: PersonType,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
}

impl<PersonType> PgResource for User<PersonType> {
    const TABLE_NAME: &'static str = super::tables::TABLE_NAME;
    const COLUMN_PREFIX: &'static str = "user";
    const TABLE_ALIAS: &'static str = "usr";
}

impl PgSelectable for User<i32> {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;
        vec![
            ID,
            USERNAME,
            HASHED_PASSWORD,
            PERSON_ID,
            CREATED_AT,
            UPDATED_AT,
        ]
    }
}
impl PgFromRow for User<i32> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            id: row.try_get(format!("{}__{ID}", column_prefix).as_str())?,
            username: row.try_get(format!("{}__{USERNAME}", column_prefix).as_str())?,
            hashed_password: row
                .try_get(format!("{}__{HASHED_PASSWORD}", column_prefix).as_str())?,
            person: row.try_get(format!("{}__{PERSON_ID}", column_prefix).as_str())?,
            created_at: row.try_get(format!("{}__{CREATED_AT}", column_prefix).as_str())?,
            updated_at: row.try_get(format!("{}__{UPDATED_AT}", column_prefix).as_str())?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for User<i32> {
    type Filter = UserFilter;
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
            .try_map(|row| Self::from_row(&row))
            .fetch_one(&mut *conn)
            .await
    }
}

impl PgSelectable for User<Person> {
    fn get_columns() -> Vec<&'static str> {
        User::<i32>::get_columns()
    }

    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: FnOnce(&'b str) -> String,
        Fp: FnOnce(&'b str) -> String,
    {
        Person::push_nest(qb, alias("psn"), prefix("person"))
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

impl PgFromRow for User<Person> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            id: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            username: row.try_get(format!("{column_prefix}__{USERNAME}").as_str())?,
            hashed_password: row.try_get(format!("{column_prefix}__{HASHED_PASSWORD}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
            person: Person::from_row_nest(row, column_prefix, "person")?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for User<Person> {
    type Filter = UserFilter;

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
            .try_map(|row| Self::from_row(&row))
            .fetch_one(&mut *conn)
            .await
    }
}
