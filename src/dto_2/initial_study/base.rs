use sqlx::{Acquire, Postgres, QueryBuilder, Row};

use crate::dto::{
    Department, EducationMethod, EducationRecipientEducation, EducationRecipientLanguage,
    EducationRecipientLivingPlace, EducationRecipientRelation, EducationRecipientReligion,
    Employee, Person, PgAsFilter, PgFromRow, PgGettable, PgJoinType, PgResource, PgSelectable,
    QbSqlx,
};

use super::InitialStudyFilter;

pub struct InitialStudy<MedicalCheckupType, EducatorType> {
    pub medical_checkup: MedicalCheckupType,
    pub taken_at: chrono::DateTime<chrono::Local>,
    pub educator: EducatorType,
    pub recipient_patient: bool,
    pub recipient_relation: EducationRecipientRelation,
    pub recipient_other_relation: Option<String>,
    pub recipient_name: Option<String>,
    pub education_acceptance: bool,
    pub rejection_reason: Option<String>,
    pub education_method: EducationMethod,
    pub other_education_method: Option<String>,
    pub recipient_education: EducationRecipientEducation,
    pub other_recipient_education: Option<String>,
    pub recipient_language_nation: bool,
    pub recipient_language_other: EducationRecipientLanguage,
    pub recipient_language_name: Option<String>,
    pub living_place: EducationRecipientLivingPlace,
    pub other_living_place: Option<String>,
    pub religion: EducationRecipientReligion,
    pub other_religion: Option<String>,
    pub religion_value: String,
    pub literature_ability: String,
    pub need_translator: bool,
    pub need_interpreter: bool,
    pub difficulty: Vec<String>,
    pub requirement: Vec<String>,
}

impl<A, B> PgResource for InitialStudy<A, B> {
    const TABLE_NAME: &'static str = super::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "insd";
    const COLUMN_PREFIX: &'static str = "initial_study";
}

impl<PersonType, DepartmentType> PgSelectable
    for InitialStudy<i32, Employee<PersonType, DepartmentType>>
where
    Employee<PersonType, DepartmentType>: PgFromRow + PgSelectable,
{
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;

        vec![
            MEDICAL_CHECKUP_ID,
            TAKEN_AT,
            EDUCATOR_ID,
            RECIPIENT_PATIENT,
            RECIPIENT_RELATION,
            RECIPIENT_OTHER_RELATION,
            RECIPIENT_NAME,
            EDUCATION_ACCEPTANCE,
            REJECTION_REASON,
            EDUCATION_METHOD,
            OTHER_EDUCATION_METHOD,
            RECIPIENT_EDUCATION,
            OTHER_RECIPIENT_EDUCATION,
            RECIPIENT_LANGUAGE_NATION,
            RECIPIENT_LANGUAGE_OTHER,
            RECIPIENT_LANGUAGE_NAME,
            LIVING_PLACE,
            OTHER_LIVING_PLACE,
            RELIGION,
            OTHER_RELIGION,
            RELIGION_VALUE,
            LITERATURE_ABILITY,
            NEED_TRANSLATOR,
            NEED_INTERPRETER,
            DIFFICULTY,
            REQUIREMENT,
        ]
    }

    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: Fn(&'b str) -> String,
        Fp: Fn(&'b str) -> String,
    {
        Employee::<PersonType, DepartmentType>::push_nest(qb, alias("edu"), prefix("educator"));
    }

    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {
        Employee::<PersonType, DepartmentType>::join(
            qb,
            PgJoinType::Inner,
            "edu",
            &table_alias,
            |left, right| format!("{left}.person_id = {right}.educator_id"),
        )
    }
}

impl<PersonType, DepartmentType> PgFromRow
    for InitialStudy<i32, Employee<PersonType, DepartmentType>>
where
    Employee<PersonType, DepartmentType>: PgFromRow,
{
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        Ok(Self {
            medical_checkup: row
                .try_get(format!("{column_prefix}__medical_checkup_id").as_str())?,
            educator: Employee::from_row_nest(row, column_prefix, "educator")?,
            taken_at: row.try_get(format!("{column_prefix}__taken_at").as_str())?,
            recipient_patient: row
                .try_get(format!("{column_prefix}__recipient_patient").as_str())?,
            recipient_relation: row
                .try_get(format!("{column_prefix}__recipient_relation").as_str())?,
            recipient_other_relation: row
                .try_get(format!("{column_prefix}__recipient_other_relation").as_str())?,
            recipient_name: row.try_get(format!("{column_prefix}__recipient_name").as_str())?,
            education_acceptance: row
                .try_get(format!("{column_prefix}__education_acceptance").as_str())?,
            rejection_reason: row.try_get(format!("{column_prefix}__rejection_reason").as_str())?,
            education_method: row.try_get(format!("{column_prefix}__education_method").as_str())?,
            other_education_method: row
                .try_get(format!("{column_prefix}__other_education_method").as_str())?,
            recipient_education: row
                .try_get(format!("{column_prefix}__recipient_education").as_str())?,
            other_recipient_education: row
                .try_get(format!("{column_prefix}__other_recipient_education").as_str())?,
            recipient_language_nation: row
                .try_get(format!("{column_prefix}__recipient_language_nation").as_str())?,
            recipient_language_other: row
                .try_get(format!("{column_prefix}__recipient_language_other").as_str())?,
            recipient_language_name: row
                .try_get(format!("{column_prefix}__recipient_language_name").as_str())?,
            living_place: row.try_get(format!("{column_prefix}__living_place").as_str())?,
            other_living_place: row
                .try_get(format!("{column_prefix}__other_living_place").as_str())?,
            religion: row.try_get(format!("{column_prefix}__religion").as_str())?,
            other_religion: row.try_get(format!("{column_prefix}__other_religion").as_str())?,
            religion_value: row.try_get(format!("{column_prefix}__religion_value").as_str())?,
            literature_ability: row
                .try_get(format!("{column_prefix}__literature_ability").as_str())?,
            need_translator: row.try_get(format!("{column_prefix}__need_translator").as_str())?,
            need_interpreter: row.try_get(format!("{column_prefix}__need_interpreter").as_str())?,
            difficulty: row.try_get(format!("{column_prefix}__difficulty").as_str())?,
            requirement: row.try_get(format!("{column_prefix}__requirement").as_str())?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for InitialStudy<i32, Employee<Person, Department>> {
    type Filter = InitialStudyFilter;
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

impl PgSelectable for InitialStudy<i32, i32> {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;

        vec![
            MEDICAL_CHECKUP_ID,
            TAKEN_AT,
            EDUCATOR_ID,
            RECIPIENT_PATIENT,
            RECIPIENT_RELATION,
            RECIPIENT_OTHER_RELATION,
            RECIPIENT_NAME,
            EDUCATION_ACCEPTANCE,
            REJECTION_REASON,
            EDUCATION_METHOD,
            OTHER_EDUCATION_METHOD,
            RECIPIENT_EDUCATION,
            OTHER_RECIPIENT_EDUCATION,
            RECIPIENT_LANGUAGE_NATION,
            RECIPIENT_LANGUAGE_OTHER,
            RECIPIENT_LANGUAGE_NAME,
            LIVING_PLACE,
            OTHER_LIVING_PLACE,
            RELIGION,
            OTHER_RELIGION,
            RELIGION_VALUE,
            LITERATURE_ABILITY,
            NEED_TRANSLATOR,
            NEED_INTERPRETER,
            DIFFICULTY,
            REQUIREMENT,
        ]
    }
}

impl PgFromRow for InitialStudy<i32, i32> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        Ok(Self {
            medical_checkup: row
                .try_get(format!("{column_prefix}__medical_checkup_id").as_str())?,
            educator: row.try_get(format!("{column_prefix}__medical_checkup_id").as_str())?,
            taken_at: row.try_get(format!("{column_prefix}__taken_at").as_str())?,
            recipient_patient: row
                .try_get(format!("{column_prefix}__recipient_patient").as_str())?,
            recipient_relation: row
                .try_get(format!("{column_prefix}__recipient_relation").as_str())?,
            recipient_other_relation: row
                .try_get(format!("{column_prefix}__recipient_other_relation").as_str())?,
            recipient_name: row.try_get(format!("{column_prefix}__recipient_name").as_str())?,
            education_acceptance: row
                .try_get(format!("{column_prefix}__education_acceptance").as_str())?,
            rejection_reason: row.try_get(format!("{column_prefix}__rejection_reason").as_str())?,
            education_method: row.try_get(format!("{column_prefix}__education_method").as_str())?,
            other_education_method: row
                .try_get(format!("{column_prefix}__other_education_method").as_str())?,
            recipient_education: row
                .try_get(format!("{column_prefix}__recipient_education").as_str())?,
            other_recipient_education: row
                .try_get(format!("{column_prefix}__other_recipient_education").as_str())?,
            recipient_language_nation: row
                .try_get(format!("{column_prefix}__recipient_language_nation").as_str())?,
            recipient_language_other: row
                .try_get(format!("{column_prefix}__recipient_language_other").as_str())?,
            recipient_language_name: row
                .try_get(format!("{column_prefix}__recipient_language_name").as_str())?,
            living_place: row.try_get(format!("{column_prefix}__living_place").as_str())?,
            other_living_place: row
                .try_get(format!("{column_prefix}__other_living_place").as_str())?,
            religion: row.try_get(format!("{column_prefix}__religion").as_str())?,
            other_religion: row.try_get(format!("{column_prefix}__other_religion").as_str())?,
            religion_value: row.try_get(format!("{column_prefix}__religion_value").as_str())?,
            literature_ability: row
                .try_get(format!("{column_prefix}__literature_ability").as_str())?,
            need_translator: row.try_get(format!("{column_prefix}__need_translator").as_str())?,
            need_interpreter: row.try_get(format!("{column_prefix}__need_interpreter").as_str())?,
            difficulty: row.try_get(format!("{column_prefix}__difficulty").as_str())?,
            requirement: row.try_get(format!("{column_prefix}__requirement").as_str())?,
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for InitialStudy<i32, i32> {
    type Filter = InitialStudyFilter;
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
