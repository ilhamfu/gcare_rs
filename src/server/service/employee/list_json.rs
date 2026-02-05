use axum::{response::IntoResponse, Json};
use serde_json::json;

use crate::{
    dto::get_employees_with_department,
    server::{route::JsonEmployeeListRoute, util::session::StateWithSession, RouteResult},
};

#[derive(Debug, serde::Deserialize)]
pub struct JsonEmployeeListQuery {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub exclude: Vec<i32>,
}

pub async fn page(
    _: JsonEmployeeListRoute,
    axum_extra::extract::Query(q): axum_extra::extract::Query<JsonEmployeeListQuery>,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let b = get_employees_with_department(
        &mut conn,
        crate::dto::GetAllWithDepartmentFilter {
            department_id: None,
            name_like: Some(q.q),
            id_not_any: Some(q.exclude),
            id_any: None,
            mapped_to_user: None,
        },
        -1,
        0,
    )
    .await?
    .into_iter()
    .map(|item| {
        json! ({
            "label": item.person.name,
            "value": item.person_id
        })
    })
    .collect::<Vec<_>>();

    Ok(Json(b))
}
