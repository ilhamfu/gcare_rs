use chrono::{DateTime, Local};

use sqlx::{postgres::PgRow, types::Json, Acquire, Postgres, QueryBuilder, Row};

use crate::dto::{PgAsFilter, PgFromRow, PgGettable, PgJoinType, PgResource, PgSelectable, QbSqlx};

use super::{
    SessionEmployee, SessionFilter, SessionPatient, SessionPayload, SessionPerson, SessionUser,
};

pub struct Session<UserType, DeviceType> {
    pub id: String,
    pub user: Option<UserType>,
    pub session_payload: SessionPayload,
    pub device: DeviceType,
    pub expired_at: DateTime<Local>,
    pub issued_at: DateTime<Local>,
    pub invalidated_at: Option<DateTime<Local>>,
}

impl<UserType, DeviceType> Session<UserType, DeviceType> {
    pub fn is_expired(&self) -> bool {
        self.expired_at < chrono::Local::now()
    }
}
impl<UserType, DeviceType> PgResource for Session<UserType, DeviceType> {
    const TABLE_NAME: &'static str = super::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "ses";
    const COLUMN_PREFIX: &'static str = "session";
}

impl PgFromRow for Session<i32, String> {
    fn from_row_base<'b>(
        row: &'b sqlx::postgres::PgRow,
        column_prefix: &'b str,
    ) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            id: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            user: row.try_get(format!("{column_prefix}__{USER_ID}").as_str())?,
            device: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            expired_at: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            issued_at: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            invalidated_at: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            session_payload: row
                .try_get::<Json<_>, _>(format!("{column_prefix}__{ID}").as_str())?
                .0,
        })
    }
}

impl PgSelectable for Session<i32, String> {
    fn get_columns() -> Vec<&'static str> {
        use super::tables::*;
        vec![
            ID,
            USER_ID,
            DEVICE_ID,
            EXPIRED_AT,
            ISSUED_AT,
            INVALIDATED_AT,
            PAYLOAD,
        ]
    }
}

#[async_trait::async_trait]
impl PgGettable for Session<i32, String> {
    type Filter = SessionFilter;

    async fn get_one<'a, 'c, A, I>(ext: A, filters: I) -> Result<Self, sqlx::Error>
    where
        A: 'c + Acquire<'a, Database = Postgres> + Send + Sync,
        I: IntoIterator<Item = Self::Filter> + Send + Sync,
    {
        let mut conn = ext.acquire().await?;
        let mut query = QueryBuilder::select::<Self>();

        query.push(" from sessions ses where true ");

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

impl PgResource for SessionUser {
    const TABLE_NAME: &'static str = super::super::user::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "usr";
    const COLUMN_PREFIX: &'static str = "user";
}

impl PgSelectable for SessionUser {
    fn get_columns() -> Vec<&'static str> {
        use super::super::user::tables::*;
        vec![
            ID,
            USERNAME,
            HASHED_PASSWORD,
            PERSON_ID,
            CREATED_AT,
            UPDATED_AT,
        ]
    }

    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: Fn(&'b str) -> String,
        Fp: Fn(&'b str) -> String,
    {
        SessionPerson::push_nest(qb, alias("psn"), prefix("person"))
    }
    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {
        SessionPerson::join(qb, PgJoinType::Left, "psn", &table_alias, |left, right| {
            format!("{left}.id = {right}.person_id")
        })
    }
}

impl PgResource for SessionPerson {
    const TABLE_NAME: &'static str = super::super::person::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "psn";
    const COLUMN_PREFIX: &'static str = "person";
}

impl PgSelectable for SessionPerson {
    fn get_columns() -> Vec<&'static str> {
        use super::super::person::tables::*;
        vec![
            ID,
            IDENTITY_NUMBER,
            NAME,
            SEX,
            BIRTHDATE,
            CREATED_AT,
            UPDATED_AT,
        ]
    }

    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: Fn(&'b str) -> String,
        Fp: Fn(&'b str) -> String,
    {
        SessionEmployee::push_nest(qb, alias("emp"), prefix("employee"));
        SessionPatient::push_nest(qb, alias("pat"), prefix("patient"));
    }

    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {
        SessionEmployee::join(qb, PgJoinType::Left, "emp", &table_alias, |left, right| {
            format!("{left}.person_id = {right}.id")
        });
        SessionPatient::join(qb, PgJoinType::Left, "pat", &table_alias, |left, right| {
            format!("{left}.person_id = {right}.id")
        });
    }
}

impl PgResource for SessionEmployee {
    const TABLE_NAME: &'static str = super::super::employee_dep::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "emp";
    const COLUMN_PREFIX: &'static str = "employee";
}

impl PgSelectable for SessionEmployee {
    fn get_columns() -> Vec<&'static str> {
        use super::super::employee_dep::tables::*;
        vec![
            PERSON_ID,
            CODE,
            CREATED_AT,
            UPDATED_AT,
            DEPARTMENT_CODE,
            DEPARTMENT_ID,
            DEPARTMENT_NAME,
        ]
    }
}

impl PgFromRow for SessionEmployee {
    fn from_row_base<'b>(row: &'b PgRow, column_prefix: &'b str) -> sqlx::Result<Self> {
        use super::super::employee_dep::tables::*;
        Ok(Self {
            code: row.try_get(format!("{column_prefix}__{CODE}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
            department_id: row.try_get(format!("{column_prefix}__{DEPARTMENT_ID}").as_str())?,
            department_code: row.try_get(format!("{column_prefix}__{DEPARTMENT_CODE}").as_str())?,
            department_name: row.try_get(format!("{column_prefix}__{DEPARTMENT_NAME}").as_str())?,
        })
    }
}

impl PgResource for SessionPatient {
    const TABLE_NAME: &'static str = super::super::patient::tables::TABLE_NAME;
    const TABLE_ALIAS: &'static str = "pat";
    const COLUMN_PREFIX: &'static str = "patient";
}

impl PgSelectable for SessionPatient {
    fn get_columns() -> Vec<&'static str> {
        use super::super::patient::tables::*;
        vec![PERSON_ID, CODE, REGISTERED_AT, CREATED_AT, UPDATED_AT]
    }
}

impl PgFromRow for SessionPatient {
    fn from_row_base<'b>(row: &'b PgRow, column_prefix: &'b str) -> sqlx::Result<Self> {
        use super::super::patient::tables::*;
        Ok(Self {
            code: row.try_get(format!("{column_prefix}__{CODE}").as_str())?,
            registered_at: row.try_get(format!("{column_prefix}__{REGISTERED_AT}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
        })
    }
}

impl PgSelectable for Session<SessionUser, String> {
    fn get_columns() -> Vec<&'static str> {
        Session::<i32, String>::get_columns()
    }

    fn push_extra<'b, Fa, Fp>(qb: &mut QueryBuilder<'b, Postgres>, alias: Fa, prefix: Fp)
    where
        Fa: Fn(&'b str) -> String,
        Fp: Fn(&'b str) -> String,
    {
        SessionUser::push_nest(qb, alias("usr"), prefix("user"));
    }

    fn push_join(qb: &mut QueryBuilder<'_, Postgres>, table_alias: String) {
        SessionUser::join(qb, PgJoinType::Left, "usr", &table_alias, |left, right| {
            format!("{left}.id = {right}.user_id")
        })
    }
}
impl PgFromRow for SessionUser {
    fn from_row_base<'b>(row: &'b PgRow, column_prefix: &'b str) -> sqlx::Result<Self> {
        use super::super::user::tables::*;
        Ok(Self {
            id: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            username: row.try_get(format!("{column_prefix}__{USERNAME}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
            person: match row
                .try_get::<Option<i32>, _>(format!("{column_prefix}__{PERSON_ID}").as_str())?
            {
                Some(_) => Some(SessionPerson::from_row_nest(row, column_prefix, "person")?),
                None => None,
            },
        })
    }
}

impl PgFromRow for SessionPerson {
    fn from_row_base<'b>(row: &'b PgRow, column_prefix: &'b str) -> sqlx::Result<Self> {
        use super::super::person::tables::*;
        Ok(Self {
            id: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            identity_number: row.try_get(format!("{column_prefix}__{IDENTITY_NUMBER}").as_str())?,
            name: row.try_get(format!("{column_prefix}__{NAME}").as_str())?,
            sex: row.try_get(format!("{column_prefix}__{SEX}").as_str())?,
            birthdate: row.try_get(format!("{column_prefix}__{BIRTHDATE}").as_str())?,
            created_at: row.try_get(format!("{column_prefix}__{CREATED_AT}").as_str())?,
            updated_at: row.try_get(format!("{column_prefix}__{UPDATED_AT}").as_str())?,
            employee: match row.try_get::<Option<i32>, _>(
                format!("{column_prefix}__employee__person_id").as_str(),
            )? {
                Some(_) => Some(SessionEmployee::from_row_nest(
                    row,
                    column_prefix,
                    "employee",
                )?),
                None => None,
            },
            patient: match row.try_get::<Option<i32>, _>(
                format!("{column_prefix}__patient__person_id").as_str(),
            )? {
                Some(_) => Some(SessionPatient::from_row_nest(
                    row,
                    column_prefix,
                    "patient",
                )?),
                None => None,
            },
        })
    }
}

impl PgFromRow for Session<SessionUser, String> {
    fn from_row_base<'b>(row: &'b PgRow, column_prefix: &'b str) -> sqlx::Result<Self> {
        use super::tables::*;
        Ok(Self {
            id: row.try_get(format!("{column_prefix}__{ID}").as_str())?,
            session_payload: row
                .try_get::<Json<_>, _>(format!("{column_prefix}__{PAYLOAD}").as_str())?
                .0,
            device: row.try_get(format!("{column_prefix}__{DEVICE_ID}").as_str())?,
            expired_at: row.try_get(format!("{column_prefix}__{EXPIRED_AT}").as_str())?,
            issued_at: row.try_get(format!("{column_prefix}__{ISSUED_AT}").as_str())?,
            invalidated_at: row.try_get(format!("{column_prefix}__{INVALIDATED_AT}").as_str())?,
            user: match row
                .try_get::<Option<i32>, _>(format!("{column_prefix}__{USER_ID}").as_str())?
            {
                Some(_) => Some(SessionUser::from_row_nest(row, column_prefix, "user")?),
                None => None,
            },
        })
    }
}

#[async_trait::async_trait]
impl PgGettable for Session<SessionUser, String> {
    type Filter = SessionFilter;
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
            .try_map(|row: PgRow| Self::from_row(&row))
            .fetch_one(&mut *conn)
            .await
    }
}
