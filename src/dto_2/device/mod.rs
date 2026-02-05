use sqlx::{postgres::PgRow, Acquire, Postgres, QueryBuilder, Row};

use super::{PgAsFilter, PgFromRow, PgGettable, PgResource, PgSelectable, QbSqlx};

mod create;
pub use create::*;

pub(super) mod tables {
    pub const TABLE_NAME: &str = "devices";
    pub const ID: &str = "id";
    pub const NAME: &str = "name";
    pub const USER_AGENT: &str = "user_agent";
    pub const IP_ADDRESS: &str = "ip_address";
}

pub struct Device {
    pub id: String,

    pub name: Option<String>,
    pub user_agent: String,
    pub ip_address: Option<String>,
}

impl PgResource for Device {
    const TABLE_NAME: &'static str = tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "dev";
    const COLUMN_PREFIX: &'static str = "device";
}

impl PgSelectable for Device {
    fn get_columns() -> Vec<&'static str> {
        use tables::*;
        vec![ID, NAME, USER_AGENT, IP_ADDRESS]
    }
}

impl PgFromRow for Device {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use tables::*;
        Ok(Self {
            id: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            name: row.try_get(format!("{column_prefix}__{NAME}").as_str())?,
            user_agent: row.try_get(format!("{column_prefix}__{USER_AGENT}").as_str())?,
            ip_address: row.try_get(format!("{column_prefix}__{IP_ADDRESS}").as_str())?,
        })
    }
}
#[async_trait::async_trait]
impl PgGettable for Device {
    type Filter = DeviceFilter;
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

pub enum DeviceFilter {
    Id(String),
}
impl PgAsFilter for DeviceFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {
        match self {
            Self::Id(id) => qb.push(" and dev.id = ").push_bind(id),
        };
    }
}
