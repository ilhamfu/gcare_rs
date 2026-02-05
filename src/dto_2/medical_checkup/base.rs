use chrono::{DateTime, Local};
use sqlx::{Acquire, Postgres, QueryBuilder, Row};

use crate::dto::{
    Patient, PgAsFilter, PgFromRow, PgGettable, PgJoinType, PgResource, PgSelectable, QbSqlx,
};

use super::MedicalCheckupFilter;

#[derive(Debug)]
pub struct MedicalCheckup<PatientType> {
    pub id: i32,
    pub code: String,
    pub patient: PatientType,
    pub registered_at: DateTime<Local>,
    pub created_at: DateTime<Local>,
    pub updated_at: Option<DateTime<Local>>,
}
impl<T> PgResource for MedicalCheckup<T> {
    const TABLE_NAME: &'static str = "medical_checkup";
    const TABLE_ALIAS: &'static str = "mc";
    const COLUMN_PREFIX: &'static str = "med_check";
}

impl PgSelectable for MedicalCheckup<i32> {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;
        vec![ID, CODE, PATIENT_ID, REGISTERED_AT, CREATED_AT, UPDATED_AT]
    }
}
impl PgFromRow for MedicalCheckup<i32> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            id: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            code: row.try_get(format!("{column_prefix}__{CODE}").as_str())?,
            patient: row.try_get(format!("{column_prefix}__{PATIENT_ID}").as_str())?,
            registered_at: row.try_get(format!("{column_prefix}__{REGISTERED_AT}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for MedicalCheckup<i32> {
    type Filter = MedicalCheckupFilter;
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
            .try_map(|item| Self::from_row(&item))
            .fetch_one(&mut *conn)
            .await
    }
}

impl<T> PgSelectable for MedicalCheckup<Patient<T>>
where
    Patient<T>: PgSelectable,
{
    fn get_columns() -> Vec<&'static str> {
        MedicalCheckup::<i32>::get_columns()
    }

    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: Fn(&'b str) -> String,
        Fp: Fn(&'b str) -> String,
    {
        Patient::<T>::push_nest(qb, alias("pat"), prefix("patient"));
    }

    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {
        Patient::<T>::join(qb, PgJoinType::Inner, "pat", &table_alias, |left, right| {
            format!("{left}.person_id = {right}.patient_id")
        })
    }
}
impl<T> PgFromRow for MedicalCheckup<Patient<T>>
where
    Patient<T>: PgFromRow,
{
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            id: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            code: row.try_get(format!("{column_prefix}__{CODE}").as_str())?,
            patient: Patient::from_row_nest(row, column_prefix, "patient")?,
            registered_at: row.try_get(format!("{column_prefix}__{REGISTERED_AT}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
        })
    }
}

#[async_trait::async_trait]
impl<T> PgGettable for MedicalCheckup<Patient<T>>
where
    Patient<T>: PgGettable + PgSelectable + Send,
    T: Unpin,
{
    type Filter = MedicalCheckupFilter;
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
