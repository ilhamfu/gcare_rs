use sqlx::PgConnection;

use super::{try_get_prefix, PrefixedFromRow, UtcDateTime};

mod create;
pub use create::*;

#[derive(Debug)]
pub struct Patient {
    pub person_id: i32,
    pub code: String,
    pub registered_at: Option<UtcDateTime>,
    pub created_at: UtcDateTime,
    pub updated_at: UtcDateTime,
}

impl PrefixedFromRow for Patient {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            person_id: try_get_prefix(row, prefix, "person_id")?,
            code: try_get_prefix(row, prefix, "code")?,
            registered_at: try_get_prefix(row, prefix, "registered_at")?,
            created_at: try_get_prefix(row, prefix, "created_at")?,
            updated_at: try_get_prefix(row, prefix, "updated_at")?,
        })
    }
}

pub async fn get_patient_by_code(
    conn: &mut PgConnection,
    code: &str,
) -> sqlx::Result<Option<Patient>> {
    sqlx::query(
        r#"
        select
            pat.person_id as patient__person_id,
            pat.code as patient__code,
            pat.registered_at as patient__registered_at,
            pat.created_at as patient__created_at,
            pat.updated_at as patient__updated_at
        from patient pat 
        where code = $1
    "#,
    )
    .bind(code)
    .try_map(|row| Patient::from_row_prefix(&row, "patient"))
    .fetch_optional(conn)
    .await
}
