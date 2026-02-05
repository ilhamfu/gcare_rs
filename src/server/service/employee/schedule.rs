use axum::{extract::State, response::IntoResponse};
use axum_extra::extract::Query;
use chrono::{Local, NaiveDate};
use sqlx::Acquire;

use crate::{
    dto::{get_employees_with_department, GetAllWithDepartmentFilter},
    server::{route::EmployeeScheduleRoute, util::session::StateWithSession, RouteResult},
    ui::pages::create_employee_scheduling_page,
};

#[derive(Debug, serde::Deserialize)]
pub struct EmployeeScheduleQuery {
    #[serde(default = "default_now")]
    date: NaiveDate,
}

fn default_now() -> NaiveDate {
    Local::now().date_naive()
}

pub async fn page(
    EmployeeScheduleRoute { employee_id }: EmployeeScheduleRoute,
    Query(q): Query<EmployeeScheduleQuery>,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    let konn = state.pool.acquire().await?;
    let empl = get_employees_with_department(konn, GetAllWithDepartmentFilter, limit, offset)
        .await
        .unwrap();

    Ok(create_employee_scheduling_page(
        &state.base_template,
        &util.user,
        empl,
        q.date,
    ))
}
