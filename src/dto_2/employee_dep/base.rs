use sqlx::{Acquire, Postgres, QueryBuilder};

use crate::dto::{
    PersonSex, PgAsFilter, PgFromRow, PgGettable, PgGettableMany, PgResource, PgSelectable, QbSqlx,
};

use super::{EmployeeDepFilter, EmployeeDepOrder};

#[derive(Debug)]
pub struct EmployeeDep<SupervisorType> {
    pub person: i32,
    pub department_id: i32,
    pub department_name: String,
    pub department_code: String,
    pub name: String,
    pub sex: PersonSex,
    pub code: String,
    pub supervisor: SupervisorType,

    pub created_at: chrono::DateTime<chrono::Local>,
    pub updated_at: Option<chrono::DateTime<chrono::Local>>,
}

impl<T> PgResource for EmployeeDep<T> {
    const TABLE_NAME: &'static str = super::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "emp";
    const COLUMN_PREFIX: &'static str = "employee";
}

impl PgSelectable for EmployeeDep<Option<i32>> {
    fn get_columns() -> Vec<&'static str> {
        pub use super::tables::*;
        vec![
            CODE,
            DEPARTMENT_ID,
            DEPARTMENT_NAME,
            DEPARTMENT_CODE,
            NAME,
            SEX,
            SUPERVISOR_ID,
            PERSON_ID,
            CREATED_AT,
            UPDATED_AT,
        ]
    }
}

impl PgFromRow for EmployeeDep<Option<i32>> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            person: Self::get_row(row, column_prefix, PERSON_ID)?,
            department_id: Self::get_row(row, column_prefix, DEPARTMENT_ID)?,
            department_name: Self::get_row(row, column_prefix, DEPARTMENT_NAME)?,
            department_code: Self::get_row(row, column_prefix, DEPARTMENT_CODE)?,
            code: Self::get_row(row, column_prefix, CODE)?,
            created_at: Self::get_row(row, column_prefix, CREATED_AT)?,
            updated_at: Self::get_row(row, column_prefix, UPDATED_AT)?,
            sex: Self::get_row(row, column_prefix, SEX)?,
            name: Self::get_row(row, column_prefix, NAME)?,
            supervisor: Self::get_row(row, column_prefix, SUPERVISOR_ID)?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for EmployeeDep<Option<i32>> {
    type Filter = EmployeeDepFilter;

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
impl PgGettableMany for EmployeeDep<Option<i32>> {
    type Order = EmployeeDepOrder;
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
        query.push(" where true");

        for filter in filters {
            filter.to_filter(&mut query);
        }

        order.to_order(&mut query);

        if limit > 0 {
            query.push(" limit ").push_bind(limit);
        }

        query.push(" offset ").push_bind(offset);

        query
            .build()
            .try_map(|row| Self::from_row(&row))
            .fetch_all(&mut *conn)
            .await
    }
}
