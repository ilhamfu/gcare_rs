use super::{try_get_prefix, EmployeeWithDepartment, PrefixedFromRow, UtcDateTime};

mod accept;
mod get_all;
mod get_not_rejected_by_user_id;
mod is_exists_by_token;
mod is_exists_by_user_id;
mod validate;

pub use accept::*;
pub use get_all::*;
pub use get_not_rejected_by_user_id::*;
pub use is_exists_by_token::*;
pub use is_exists_by_user_id::*;
pub use validate::*;

#[derive(Default)]
pub struct EmployeeMappingRequest {
    pub request_token: String,
    pub user_id: i32,
    pub employee_id: i32,
    pub requested_at: UtcDateTime,
    pub accepted: Option<bool>,
    pub validated_at: Option<UtcDateTime>,
    pub validated_by_id: Option<i32>,
}

pub struct EmployeeMappingRequestWithEmployee {
    pub(in crate::dto) request: EmployeeMappingRequest,
    pub employee: EmployeeWithDepartment,
}

impl std::ops::Deref for EmployeeMappingRequestWithEmployee {
    type Target = EmployeeMappingRequest;
    fn deref(&self) -> &Self::Target {
        &self.request
    }
}

impl PrefixedFromRow for EmployeeMappingRequest {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(EmployeeMappingRequest {
            request_token: try_get_prefix(row, prefix, "request_token")?,
            user_id: try_get_prefix(row, prefix, "user_id")?,
            employee_id: try_get_prefix(row, prefix, "employee_id")?,
            requested_at: try_get_prefix(row, prefix, "requested_at")?,
            accepted: try_get_prefix(row, prefix, "accepted")?,
            validated_at: try_get_prefix(row, prefix, "validated_at")?,
            validated_by_id: try_get_prefix(row, prefix, "validated_by_id")?,
        })
    }
}
