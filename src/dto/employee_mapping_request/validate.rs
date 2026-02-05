use sqlx::PgConnection;

use crate::server::RouteResult;

use super::EmployeeMappingRequest;

#[derive(Default)]
pub struct ValidateEmployeeMappingRequestInput {
    pub request: EmployeeMappingRequest,
    pub accept: bool,
    pub reason: Option<String>,
}

pub async fn validate_employee_mapping_request_by_token(
    conn: &mut PgConnection,
    input: ValidateEmployeeMappingRequestInput,
) -> RouteResult<()> {
    sqlx::query("update employee_mapping_request set accept = $1, reason=$2 where token=$3")
        .bind(input.accept)
        .bind(input.reason)
        .bind(input.request.request_token)
        .execute(conn)
        .await?;

    Ok(())
}
