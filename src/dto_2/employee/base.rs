use chrono::{DateTime, Local};
use sqlx::{Acquire, Postgres, QueryBuilder, Row};

use crate::dto::{Department, PgJoinType, PgResource, QbSqlx};

use super::{
    super::{Person, PgAsFilter, PgFromRow, PgGettable, PgSelectable},
    EmployeeFilter,
};

impl PgAsFilter for EmployeeFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {
        match self {
            Self::Id(id) => {
                qb.push(" and emp.person_id = ").push_bind(id);
            }
        };
    }
}

#[derive(Debug)]
pub struct Employee<PersonType, DepartmentType> {
    pub person: PersonType,
    pub department: DepartmentType,
    pub code: String,

    pub created_at: DateTime<Local>,
    pub updated_at: Option<DateTime<Local>>,
}
impl<A, B> PgResource for Employee<A, B> {
    const TABLE_NAME: &'static str = super::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "emp";
    const COLUMN_PREFIX: &'static str = "employee";
}

impl PgSelectable for Employee<i32, i32> {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;
        vec![CODE, DEPARTMENT_ID, PERSON_ID, CREATED_AT, UPDATED_AT]
    }
}

impl PgFromRow for Employee<i32, i32> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            person: row.try_get(format!("{column_prefix}__{PERSON_ID}").as_str())?,
            code: row.try_get(format!("{column_prefix}__{CODE}").as_str())?,
            department: row.try_get(format!("{column_prefix}__{DEPARTMENT_ID}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for Employee<i32, i32> {
    type Filter = EmployeeFilter;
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

impl PgSelectable for Employee<i32, Department> {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;
        vec![CODE, DEPARTMENT_ID, PERSON_ID, CREATED_AT, UPDATED_AT]
    }
    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: FnOnce(&'b str) -> String,
        Fp: FnOnce(&'b str) -> String,
    {
        Department::push_nest(qb, alias("dep"), prefix("department"))
    }

    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {
        Department::join(
            qb,
            crate::dto::PgJoinType::Inner,
            "dep",
            &table_alias,
            |left, right| format!("{left}.id = {right}.department_id"),
        );
    }
}

impl PgFromRow for Employee<i32, Department> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            person: row.try_get(format!("{column_prefix}__{PERSON_ID}").as_str())?,
            code: row.try_get(format!("{column_prefix}__{CODE}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
            department: Department::from_row_nest(row, column_prefix, "department")?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for Employee<i32, Department> {
    type Filter = EmployeeFilter;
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

impl PgSelectable for Employee<Person, Department> {
    fn get_columns() -> Vec<&'static str> {
        Employee::<i32, i32>::get_columns()
    }

    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {
        Department::join(qb, PgJoinType::Inner, "dep", &table_alias, |left, right| {
            format!("{left}.id = {right}.department_id")
        });
        Person::join(qb, PgJoinType::Inner, "psn", &table_alias, |left, right| {
            format!("{left}.id = {right}.person_id")
        });
    }

    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: Fn(&'b str) -> String,
        Fp: Fn(&'b str) -> String,
    {
        Department::push_nest(qb, alias("dep"), prefix("department"));
        Person::push_nest(qb, alias("psn"), prefix("person"))
    }
}

impl PgFromRow for Employee<Person, Department> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            person: Person::from_row_nest(row, column_prefix, "person")?,
            department: Department::from_row_nest(row, column_prefix, "department")?,
            code: row.try_get(format!("{column_prefix}__{CODE}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
        })
    }
}
#[async_trait::async_trait]
impl PgGettable for Employee<Person, Department> {
    type Filter = EmployeeFilter;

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
