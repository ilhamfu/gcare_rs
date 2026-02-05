use sqlx::{Acquire, Postgres, QueryBuilder};

use crate::dto::{
    EducationMedia, EducationMethod, EducationRecipientRelation, EmployeeDep, PgAsFilter,
    PgFromRow, PgGettable, PgGettableMany, PgResource, PgSelectable, QbSqlx,
};

use super::EducationFilter;

#[derive(Debug)]
pub struct Education<EducatorType, MedicalCheckupType, VerifierType> {
    pub id: i32,
    pub taken_at: chrono::DateTime<chrono::Local>,
    pub medical_checkup: MedicalCheckupType,
    pub educator: EducatorType,

    pub recipient_patient: bool,
    pub recipient_relation: EducationRecipientRelation,
    pub recipient_other_relation: Option<String>,
    pub recipient_name: Option<String>,

    pub method: EducationMethod,
    pub other_method: Option<String>,

    pub media: EducationMedia,
    pub other_media: Option<String>,
    pub media_code: Option<String>,

    pub topic: String,
    pub description: String,

    pub difficulty: Vec<String>,
    pub requirement: Vec<String>,

    pub verified_at: Option<chrono::DateTime<chrono::Local>>,
    pub verified_by: Option<VerifierType>,
}

impl<EducatorType, MedCheckType, VerifierType> PgResource
    for Education<EducatorType, MedCheckType, VerifierType>
{
    const TABLE_NAME: &'static str = super::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "edu";
    const COLUMN_PREFIX: &'static str = "education";
}

impl PgSelectable for Education<EmployeeDep<Option<i32>>, i32, EmployeeDep<Option<i32>>> {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;
        vec![
            ID,
            TAKEN_AT,
            MEDICAL_CHECKUP_ID,
            EDUCATOR_ID,
            RECIPIENT_PATIENT,
            RECIPIENT_RELATION,
            RECIPIENT_OTHER_RELATION,
            RECIPIENT_NAME,
            METHOD,
            OTHER_METHOD,
            TOPIC,
            DESCRIPTION,
            MEDIA,
            OTHER_MEDIA,
            MEDIA_CODE,
            DIFFICULTY,
            REQUIREMENT,
            VERIFIED_BY_ID,
            VERIFIED_AT,
        ]
    }

    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: Fn(&'b str) -> String,
        Fp: Fn(&'b str) -> String,
    {
        EmployeeDep::<Option<i32>>::push_nest(qb, alias("edu_emp"), prefix("educator_employee"));
        EmployeeDep::<Option<i32>>::push_nest(qb, alias("ver_emp"), prefix("verifier_employee"));
    }

    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {
        EmployeeDep::<Option<i32>>::join(
            qb,
            crate::dto::PgJoinType::Inner,
            "edu_emp",
            &table_alias,
            |left, right| format!("{left}.person_id = {right}.educator_id"),
        );
        EmployeeDep::<Option<i32>>::join(
            qb,
            crate::dto::PgJoinType::Left,
            "ver_emp",
            &table_alias,
            |left, right| format!("{left}.person_id = {right}.verified_by_id"),
        );
    }
}

impl PgFromRow for Education<EmployeeDep<Option<i32>>, i32, EmployeeDep<Option<i32>>> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            id: Self::get_row(row, column_prefix, ID)?,
            taken_at: Self::get_row(row, column_prefix, TAKEN_AT)?,
            medical_checkup: Self::get_row(row, column_prefix, MEDICAL_CHECKUP_ID)?,
            educator: EmployeeDep::from_row_nest(row, column_prefix, "educator_employee")?,
            recipient_patient: Self::get_row(row, column_prefix, RECIPIENT_PATIENT)?,
            recipient_relation: Self::get_row(row, column_prefix, RECIPIENT_RELATION)?,
            recipient_other_relation: Self::get_row(row, column_prefix, RECIPIENT_OTHER_RELATION)?,
            recipient_name: Self::get_row(row, column_prefix, RECIPIENT_NAME)?,
            method: Self::get_row(row, column_prefix, METHOD)?,
            other_method: Self::get_row(row, column_prefix, OTHER_METHOD)?,
            media: Self::get_row(row, column_prefix, MEDIA)?,
            other_media: Self::get_row(row, column_prefix, OTHER_MEDIA)?,
            media_code: Self::get_row(row, column_prefix, MEDIA_CODE)?,
            topic: Self::get_row(row, column_prefix, TOPIC)?,
            description: Self::get_row(row, column_prefix, DESCRIPTION)?,
            difficulty: Self::get_row(row, column_prefix, DIFFICULTY)?,
            requirement: Self::get_row(row, column_prefix, REQUIREMENT)?,
            verified_at: Self::get_row(row, column_prefix, VERIFIED_AT)?,
            verified_by: if Self::get_row::<Option<i32>>(row, column_prefix, VERIFIED_BY_ID)?
                .is_some()
            {
                Some(EmployeeDep::from_row_nest(
                    row,
                    column_prefix,
                    "verifier_employee",
                )?)
            } else {
                None
            },
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for Education<EmployeeDep<Option<i32>>, i32, EmployeeDep<Option<i32>>> {
    type Filter = EducationFilter;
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
impl PgGettableMany for Education<EmployeeDep<Option<i32>>, i32, EmployeeDep<Option<i32>>> {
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
