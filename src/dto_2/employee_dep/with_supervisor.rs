use sqlx::{Acquire, Postgres, QueryBuilder};
use tracing::warn;

use crate::dto::{PgAsFilter, PgFromRow, PgGettable, PgSelectable, QbSqlx};

use super::{EmployeeDep, EmployeeDepFilter};

impl PgSelectable for EmployeeDep<Option<EmployeeDep<Option<i32>>>> {
    fn get_columns() -> Vec<&'static str> {
        EmployeeDep::<Option<i32>>::get_columns()
    }

    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: Fn(&'b str) -> String,
        Fp: Fn(&'b str) -> String,
    {
        EmployeeDep::<Option<i32>>::push_nest(qb, alias("svs_emp"), prefix("supervisor_employee"));
    }

    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {
        EmployeeDep::<Option<i32>>::join(
            qb,
            crate::dto::PgJoinType::Left,
            "svs_emp",
            &table_alias,
            |left, right| format!("{right}.supervisor_id = {left}.person_id"),
        );
    }
}

impl PgFromRow for EmployeeDep<Option<EmployeeDep<Option<i32>>>> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        {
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
                supervisor: if Self::get_row::<Option<i32>>(row, column_prefix, "supervisor_id")?
                    .is_some()
                {
                    warn!("kok jalan");
                    Some(EmployeeDep::<Option<i32>>::from_row_nest(
                        row,
                        column_prefix,
                        "supervisor_employee",
                    )?)
                } else {
                    None
                },
            })
        }
    }
}

#[async_trait::async_trait]
impl PgGettable for EmployeeDep<Option<EmployeeDep<Option<i32>>>> {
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
