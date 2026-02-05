use axum::response::IntoResponse;
use axum_extra::extract::Query;

use crate::{
    dto::{get_employees_with_department, GetAllWithDepartmentFilter},
    server::{route::PartialEmployeeListRoute, util::session::StateWithSession, RouteResult},
    ui::partials::SelectEmployeeDialog,
};

#[derive(serde::Deserialize)]
pub struct EmployeeListPartialFilter {
    #[serde(default)]
    pub department_id: Option<i32>,
    #[serde(default, rename = "q")]
    pub name_like: Option<String>,
    #[serde(default)]
    pub id_not_any: Option<Vec<i32>>,
    #[serde(default)]
    pub id_any: Option<Vec<i32>>,
    #[serde(default)]
    pub mapped_to_user: Option<bool>,
}

pub async fn partial(
    _: PartialEmployeeListRoute,
    state: StateWithSession,
    Query(q): Query<EmployeeListPartialFilter>,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let employees = get_employees_with_department(
        &mut conn,
        GetAllWithDepartmentFilter {
            department_id: q.department_id,
            name_like: q.name_like,
            id_not_any: q.id_not_any,
            id_any: q.id_any,
            mapped_to_user: q.mapped_to_user,
        },
        20,
        0,
    )
    .await?;

    Ok(SelectEmployeeDialog::partial(&employees, &[]))
}
