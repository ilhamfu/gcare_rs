use std::collections::BTreeMap;

use super::{try_get_prefix, PrefixedFromRow, UtcDateTime};

mod clear_payload;
mod clear_user;
mod create_empty;
mod extend_expiry_time;
mod get_for_middleware;

pub use clear_payload::*;
pub use clear_user::*;
pub use create_empty::*;
pub use extend_expiry_time::*;
pub use get_for_middleware::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct SessionPayload {
    pub errors: SessionErrorsPayload,
    pub messages: BTreeMap<String, String>,
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct SessionErrorsPayload(pub BTreeMap<String, String>);

impl std::fmt::Debug for SessionErrorsPayload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionErrorsPayload").finish()
    }
}

#[derive(Debug)]
pub struct Session {
    pub id: String,
    pub user_id: Option<i32>,
    pub device_id: String,
    pub invalidated_at: Option<UtcDateTime>,
    pub expired_at: Option<UtcDateTime>,
    pub issued_at: UtcDateTime,
    pub payload: SessionPayload,
}

impl PrefixedFromRow for Session {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(row, prefix, "id")?,
            user_id: try_get_prefix(row, prefix, "user_id")?,
            device_id: try_get_prefix(row, prefix, "device_id")?,
            invalidated_at: try_get_prefix(row, prefix, "invalidated_at")?,
            expired_at: try_get_prefix(row, prefix, "expired_at")?,
            issued_at: try_get_prefix(row, prefix, "issued_at")?,
            payload: try_get_prefix::<Option<sqlx::types::Json<_>>>(row, prefix, "payload")?
                .and_then(|item| item.0)
                .unwrap_or_default(),
        })
    }
}
