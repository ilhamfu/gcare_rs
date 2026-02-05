use crate::{
    dto::{get_employees_with_department_and_supervisor, GetAllWithDepartmentFilter},
    server::util::{deserialize_opt_if_negative, session::StateWithSession},
};
use axum::response::IntoResponse;
use axum_extra::extract::Query;

use crate::{
    server::{route::EmployeeListRoute, util::htmx::HtmxRequest, RouteResult},
    ui::pages::{create_employee_list_page, create_employee_list_partial},
};

#[derive(Debug, serde::Deserialize)]
pub struct EmployeeListQueryParam {
    #[serde(default)]
    q: String,
    #[serde(default, deserialize_with = "deserialize_opt_if_negative")]
    dep: Option<i32>,
    #[serde(default)]
    exclude: Vec<i32>,
}

pub async fn page(
    _: EmployeeListRoute,
    Query(query): Query<EmployeeListQueryParam>,
    state: StateWithSession,
    hx_opt: Option<HtmxRequest>,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let employees = get_employees_with_department_and_supervisor(
        &mut conn,
        GetAllWithDepartmentFilter {
            department_id: query.dep,
            name_like: Some(query.q),
            id_not_any: Some(query.exclude.clone()),
            id_any: None,
            mapped_to_user: None,
        },
        10,
        0,
    )
    .await?;

    match hx_opt {
        Some(_) => Ok(create_employee_list_partial(&employees)),
        _ => {
            let excluded_emp = get_employees_with_department_and_supervisor(
                &mut conn,
                GetAllWithDepartmentFilter {
                    department_id: None,
                    name_like: None,
                    id_not_any: None,
                    id_any: Some(query.exclude.clone()),
                    mapped_to_user: None,
                },
                10,
                0,
            )
            .await?;
            Ok(create_employee_list_page(
                &state.base_template,
                &state.session.user,
                &excluded_emp,
                &employees,
            ))
        }
    }
}
