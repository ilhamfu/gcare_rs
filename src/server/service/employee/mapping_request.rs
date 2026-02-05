use crate::{
    dto::{
        accept_employee_mapping_request, add_employee_role_to_user,
        get_all_employee_mapping_request, is_valid_employee_mapping_request_exists_by_user_id,
        remove_new_user_role, set_user_person_from_employee_mapping_request,
        EmployeeMappingRequestFilter,
    },
    server::{
        errors::Error,
        route::{EmployeeMappingRequestAcceptRoute, EmployeeMappingRequestRoute},
        util::session::StateWithSession,
    },
    ui::pages::{create_employee_mapping_list_partial, create_employee_mapping_request_page},
};
use axum::{http::StatusCode, response::IntoResponse};
use axum_extra::extract::Query;
use sqlx::Acquire;

use crate::server::{util::htmx::HtmxRequest, RouteResult};

#[derive(Debug, serde::Deserialize)]
pub struct EmployeeMappingQueryParam {
    #[serde(default)]
    token: Option<String>,
}

pub async fn page(
    _: EmployeeMappingRequestRoute,
    Query(query): Query<EmployeeMappingQueryParam>,
    state: StateWithSession,
    hx_opt: Option<HtmxRequest>,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let filter = Some(EmployeeMappingRequestFilter {
        token: query.token.clone(),
        status: Some(crate::dto::EmployeeMappingRequestFilterStatus::NeedVerified),
    });

    let employees = get_all_employee_mapping_request(&mut conn, filter, 10, 0).await?;

    match hx_opt {
        Some(HtmxRequest { boosted: false, .. }) => {
            Ok(create_employee_mapping_list_partial(&employees))
        }
        _ => Ok(create_employee_mapping_request_page(
            &state.base_template,
            &state.session.user,
            query.token.as_deref(),
            &employees,
        )),
    }
}

pub async fn accept_process(
    EmployeeMappingRequestAcceptRoute { id }: EmployeeMappingRequestAcceptRoute,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    if !is_valid_employee_mapping_request_exists_by_user_id(&mut conn, id).await? {
        return Err(Error::not_found("Permintaan pemetaan tidak ditemukan"));
    }
    let mut trans = conn.begin().await?;

    accept_employee_mapping_request(&mut trans, id, state.session.user_id.unwrap()).await?;
    remove_new_user_role(&mut trans, id).await?;
    add_employee_role_to_user(&mut trans, id).await?;
    set_user_person_from_employee_mapping_request(&mut trans, id).await?;

    trans.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}
