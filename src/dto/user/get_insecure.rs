use sqlx::{postgres::PgRow, PgConnection, Row};

use super::super::{try_get_prefix, PrefixedFromRow, UtcDateTime};

pub struct InsecureUser {
    pub id: i32,
    pub username: String,
    pub person_id: Option<i32>,
    pub hashed_password: String,
    pub created_at: UtcDateTime,
    pub updated_at: UtcDateTime,
}

impl PrefixedFromRow for InsecureUser {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(row, prefix, "id")?,
            username: try_get_prefix(row, prefix, "username")?,
            person_id: try_get_prefix(row, prefix, "person_id")?,
            hashed_password: try_get_prefix(row, prefix, "hashed_password")?,
            created_at: try_get_prefix(row, prefix, "created_at")?,
            updated_at: try_get_prefix(row, prefix, "updated_at")?,
        })
    }
}

pub async fn get_insecure_user_by_credential(
    state: &mut PgConnection,
    credential: &str,
) -> Result<Option<InsecureUser>, sqlx::Error> {
    sqlx::query(
        "select 
            id as user__id,
            username as user__username,
            person_id as user__person_id, 
            hashed_password as user__hashed_password,
            created_at as user__created_at,
            updated_at as user__updated_at 
        from users 
        where username = $1",
    )
    .bind(credential)
    .try_map(|row| InsecureUser::from_row_prefix(&row, "user"))
    .fetch_optional(state)
    .await
}
