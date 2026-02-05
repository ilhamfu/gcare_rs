use axum::response::IntoResponse;
use axum_extra::extract::Query;

use crate::{
    dto::get_departments,
    server::{route::PartialDepartmentListRoute, util::session::StateWithSession, RouteResult},
    ui::partials::SelectDepartmentDialog,
};

#[derive(serde::Deserialize)]
pub struct DepartmentPartialFilter {
    #[serde(default, rename = "q")]
    pub name_like: Option<String>,
    #[serde(default)]
    pub selected: Vec<i32>,
}

pub async fn partial(
    _: PartialDepartmentListRoute,
    state: StateWithSession,
    Query(q): Query<DepartmentPartialFilter>,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let selected_employees = get_departments(
        &mut conn,
        Some(crate::dto::DepartmentFilter {
            name_like: None,
            id_any: Some(q.selected.clone()),
            id_not_any: None,
        }),
        20,
        0,
    )
    .await?;
    let employees = get_departments(
        &mut conn,
        Some(crate::dto::DepartmentFilter {
            name_like: q.name_like,
            id_any: None,
            id_not_any: Some(q.selected),
        }),
        20,
        0,
    )
    .await?;

    Ok(SelectDepartmentDialog::partial(
        &employees,
        &selected_employees,
    ))
}
