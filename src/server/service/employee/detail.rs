use axum::{
    extract::State,
    response::{IntoResponse, Redirect},
};
use axum_extra::extract::Form;
use serde::Deserialize;

use crate::{
    dto::{get_employee_with_department_and_supervisor_by_id, update_employee_department},
    server::{
        route::{
            AxumToRoute, EmployeeDetailRoute, EmployeeUpdateDepartmentRoute,
            EmployeeUpdateSupervisorRoute,
        },
        state::AppRepoState,
        util::session::StateWithSession,
        RouteResult,
    },
    ui::pages::create_employee_detail_page,
    util::OptionExtension,
};

pub async fn page(
    EmployeeDetailRoute { employee_id }: EmployeeDetailRoute,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let empl = get_employee_with_department_and_supervisor_by_id(&mut conn, employee_id, None)
        .await?
        .some_or_not_found("Pegawai tidak ditemukan")?;

    Ok(create_employee_detail_page(
        &state.base_template,
        &state.session.user,
        empl,
    ))
}

#[derive(Debug, Deserialize)]
pub struct UpdateDepartmentForm {
    new_department_id: i32,
}

pub async fn update_department_process(
    EmployeeUpdateDepartmentRoute { employee_id }: EmployeeUpdateDepartmentRoute,
    State(state): AppRepoState,
    Form(form): Form<UpdateDepartmentForm>,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    update_employee_department(&mut conn, employee_id, form.new_department_id).await?;
    Ok(Redirect::to_route(EmployeeDetailRoute { employee_id }))
}

#[derive(Debug, Deserialize)]
pub struct UpdateSupervisorForm {
    new_supervisor_id: i32,
}

pub async fn update_supervisor_process(
    EmployeeUpdateSupervisorRoute { employee_id }: EmployeeUpdateSupervisorRoute,
    state: StateWithSession,
    Form(form): Form<UpdateSupervisorForm>,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    update_employee_department(&mut conn, employee_id, form.new_supervisor_id).await?;
    Ok(Redirect::to_route(EmployeeDetailRoute { employee_id }))
}
