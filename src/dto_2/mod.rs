mod auth;
mod department;
mod device;
mod education;
mod education_template;
mod employee;
mod employee_dep;
mod initial_study;
mod media;
mod media_signed_url;
mod medical_checkup;
mod patient;
mod person;
mod session;
mod user;

use std::fmt::Display;

pub use auth::*;
pub use department::*;
pub use device::*;
pub use education::*;
pub use education_template::*;
pub use employee::*;
pub use employee_dep::*;
pub use initial_study::*;
pub use media::*;
pub use media_signed_url::*;
pub use medical_checkup::*;
pub use patient::*;
pub use person::*;
pub use session::*;
pub use user::*;

use sqlx::{
    postgres::{PgAdvisoryLockKey, PgRow},
    Acquire, Postgres, QueryBuilder, Row,
};

pub trait PgResource {
    const TABLE_NAME: &'static str;
    const TABLE_ALIAS: &'static str;
    const COLUMN_PREFIX: &'static str;
}
pub enum PgJoinType {
    Inner,
    Outer,
    Right,
    Left,
}
pub struct PgJoin<'a> {
    join_type: PgJoinType,
    source: (&'a str, &'a str),
    target: &'a str,
    constrait: String,
}

impl<'a> PgJoin<'a> {
    pub fn new<F>(
        join_type: PgJoinType,
        source: (&'a str, &'a str),
        target: &'a str,
        result: F,
    ) -> Self
    where
        F: FnOnce(String, &'a str) -> String,
    {
        Self {
            join_type,
            source,
            target,
            constrait: result(format!("{}__{}", target, source.1), target),
        }
    }

    pub fn push(self, qb: &'a mut QueryBuilder<'a, Postgres>) {
        qb.push(match self.join_type {
            PgJoinType::Inner => " inner",
            PgJoinType::Outer => " outer",
            PgJoinType::Right => " right",
            PgJoinType::Left => " left",
        });

        qb.push(format!(
            " join {} {}__{} on {}",
            self.source.0, self.target, self.source.1, self.constrait
        ));
    }
}

pub trait PgSelectable: PgResource {
    fn get_columns() -> Vec<&'static str>;
    fn push_select(qb: &mut QueryBuilder<'_, Postgres>) {
        Self::push_select_base(qb, Self::TABLE_ALIAS, Self::COLUMN_PREFIX);
    }

    fn push_select_base(
        qb: &mut QueryBuilder<'_, Postgres>,

        table_alias: &str,
        column_prefix: &str,
    ) {
        let mut columns = Self::get_columns().into_iter();

        if let Some(item) = columns.next() {
            qb.push(format!("{table_alias}.{item} as {column_prefix}__{item}",));

            for item in columns {
                qb.push(format!(",{table_alias}.{item} as {column_prefix}__{item}"));
            }
        }

        Self::push_extra(
            qb,
            |alias| format!("{table_alias}__{alias}"),
            |prefix| format!("{column_prefix}__{prefix}"),
        );
    }
    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: Fn(&'b str) -> String,
        Fp: Fn(&'b str) -> String,
    {
    }
    fn push_nest(qb: &mut QueryBuilder<'_, Postgres>, aliases: String, prefixes: String) {
        qb.push(", ");
        Self::push_select_base(qb, &aliases, &prefixes)
    }
    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {}
    fn join<'a, 'b>(
        qb: &mut QueryBuilder<'a, Postgres>,
        ty: PgJoinType,
        table_alias: &'a str,
        prev_alias: &'b str,
        constrait: impl FnOnce(String, &'b str) -> String,
    ) {
        qb.push(match ty {
            PgJoinType::Inner => " inner",
            PgJoinType::Outer => " outer",
            PgJoinType::Right => " right",
            PgJoinType::Left => " left",
        });

        qb.push(format!(
            " join {} {}__{} on {}",
            Self::TABLE_NAME,
            prev_alias,
            table_alias,
            constrait(format!("{prev_alias}__{table_alias}"), prev_alias)
        ));

        Self::push_join(qb, format!("{prev_alias}__{table_alias}"));
    }
}

#[async_trait::async_trait]
pub trait PgGettable: Sized + PgFromRow + PgSelectable
where
    Self: Sized,
{
    type Filter: PgAsFilter;

    async fn get_one<'a, 'c, A, I>(ext: A, filter: I) -> Result<Self, sqlx::Error>
    where
        A: 'c + Acquire<'a, Database = Postgres> + Send + Sync,
        I: IntoIterator<Item = Self::Filter> + Send + Sync;
}

pub trait PgFromRow: Sized + PgResource {
    fn get_row<'b, T: sqlx::Type<sqlx::Postgres> + sqlx::Decode<'b, sqlx::Postgres>>(
        row: &'b PgRow,
        prefix: &str,
        column_name: &str,
    ) -> sqlx::Result<T> {
        row.try_get(format!("{prefix}__{column_name}").as_str())
    }
    fn from_row(row: &PgRow) -> sqlx::Result<Self> {
        Self::from_row_base(row, Self::COLUMN_PREFIX)
    }
    fn from_row_nest<'b>(
        row: &'b PgRow,
        parent_prefix: &'b str,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        Self::from_row_base(row, &format!("{parent_prefix}__{column_prefix}"))
    }
    fn from_row_base<'b>(row: &'b PgRow, column_prefix: &'b str) -> sqlx::Result<Self>;
}

#[async_trait::async_trait]
pub trait PgCount: Sized + PgResource {
    type Filter: PgAsFilter;
    async fn count<'a, 'c, A, I>(ext: A, filters: I) -> Result<i32, sqlx::Error>
    where
        A: 'c + Acquire<'a, Database = Postgres> + Send + Sync,
        I: IntoIterator<Item = Self::Filter> + Send + Sync,
    {
        let mut conn = ext.acquire().await?;

        let mut q = QueryBuilder::new("select count(*) as count from ");
        q.push(Self::TABLE_NAME)
            .push(" ")
            .push(Self::TABLE_ALIAS)
            .push(" where true ");

        for filter in filters {
            filter.to_filter(&mut q);
        }

        q.build()
            .try_map(|a: PgRow| a.try_get("count"))
            .fetch_one(&mut *conn)
            .await
    }
}

pub trait PgAsFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>);
}

impl PgAsFilter for () {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {}
}

pub trait QbSqlx {
    fn select<S>() -> Self
    where
        S: PgSelectable;
}

impl<'a> QbSqlx for QueryBuilder<'a, Postgres> {
    fn select<S>() -> Self
    where
        S: PgSelectable,
    {
        let mut qb = Self::new("select ");

        S::push_select(&mut qb);
        qb.push(format!(" from {} {}", S::TABLE_NAME, S::TABLE_ALIAS));
        S::push_join(&mut qb, S::TABLE_ALIAS.to_owned());
        qb
    }
}

#[async_trait::async_trait]
pub trait PgGettableMany: PgGettable {
    type Order;
    async fn get_many<'a, 'c, A, I>(
        ext: A,
        filters: I,
        limit: i32,
        offset: i32,
        order: Self::Order,
    ) -> Result<Vec<Self>, sqlx::Error>
    where
        A: 'c + Acquire<'a, Database = Postgres> + Send + Sync,
        I: IntoIterator<Item = Self::Filter> + Send + Sync;
}

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "enum_education_recipient_relation")]
pub enum EducationRecipientRelation {
    #[sqlx(rename = "patient_only")]
    Only,
    #[sqlx(rename = "parent")]
    Parent,
    #[sqlx(rename = "child")]
    Child,
    #[sqlx(rename = "spouse")]
    Spouse,
    #[sqlx(rename = "other")]
    Other,
}

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "enum_education_method")]
pub enum EducationMethod {
    #[sqlx(rename = "verbal")]
    Verbal,
    #[sqlx(rename = "written")]
    Written,
    #[sqlx(rename = "demo")]
    Demo,
    #[sqlx(rename = "other")]
    Other,
}
impl Display for EducationMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            EducationMethod::Verbal => "verbal",
            EducationMethod::Written => "written",
            EducationMethod::Demo => "demo",
            EducationMethod::Other => "other",
        })
    }
}

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "enum_education_media")]
pub enum EducationMedia {
    #[sqlx(rename = "none")]
    None,
    #[sqlx(rename = "leaflet")]
    Leaflet,
    #[sqlx(rename = "audio_visual")]
    AudioVisual,
    #[sqlx(rename = "flip_sheet")]
    FlipSheet,
    #[sqlx(rename = "other")]
    Other,
}

impl Display for EducationMedia {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            EducationMedia::None => "none",
            EducationMedia::Leaflet => "leaflet",
            EducationMedia::AudioVisual => "audio_visual",
            EducationMedia::FlipSheet => "flip_sheet",
            EducationMedia::Other => "other",
        })
    }
}

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "enum_education_recipient_education")]
pub enum EducationRecipientEducation {
    #[sqlx(rename = "elementary")]
    Elementary,
    #[sqlx(rename = "junior_high")]
    JuniorHigh,
    #[sqlx(rename = "senior_high")]
    SeniorHigh,
    #[sqlx(rename = "diploma")]
    Diploma,
    #[sqlx(rename = "bachelor")]
    Bachelor,
    #[sqlx(rename = "master")]
    Master,
    #[sqlx(rename = "other")]
    Other,
}

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "enum_education_language")]
pub enum EducationRecipientLanguage {
    #[sqlx(rename = "only")]
    Only,
    #[sqlx(rename = "traditional")]
    Traditional,
    #[sqlx(rename = "foreign")]
    Foreign,
}

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "enum_education_recipient_living_place")]
pub enum EducationRecipientLivingPlace {
    #[sqlx(rename = "home")]
    Home,
    #[sqlx(rename = "parent")]
    Parent,
    #[sqlx(rename = "spouse")]
    Spouse,
    #[sqlx(rename = "offspring")]
    Offspring,
    #[sqlx(rename = "other")]
    Other,
}

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "enum_education_recipient_religion")]
pub enum EducationRecipientReligion {
    #[sqlx(rename = "islam")]
    Islam,
    #[sqlx(rename = "catholic")]
    Catholic,
    #[sqlx(rename = "christian")]
    Christian,
    #[sqlx(rename = "hindu")]
    Hindu,
    #[sqlx(rename = "budha")]
    Budha,
    #[sqlx(rename = "konghuchu")]
    Konghuchu,
    #[sqlx(rename = "other")]
    Other,
}
