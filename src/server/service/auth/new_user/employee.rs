use axum::response::{IntoResponse, Redirect};
use axum_extra::extract::{Form, Query};

use crate::{
    dto::{
        body_parser::{new_user::employee::request::NewUserEmployeeBody, BodyParser},
        get_employee_with_department_and_supervisor_by_id,
        get_not_accepted_employee_mapping_request_by_user_id, request_employee_mapping,
    },
    server::{
        route::{AxumToRoute, NewUserEmployeeRoute, NewUserEmployeeSelectedEmployeePartialRoute},
        util::{htmx::HtmxRequest, session::StateWithSession},
        RouteResult,
    },
    ui::pages::{
        create_new_user_employee_page, new_user_employee_select_employee_button_partial,
        new_user_employee_selected_employee_display_partial,
    },
    util::{generate_ids, OptionExtension},
};

pub async fn page(
    _: NewUserEmployeeRoute,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let rme = get_not_accepted_employee_mapping_request_by_user_id(
        &mut conn,
        state.session.user_id.unwrap(),
    )
    .await?;
    Ok(create_new_user_employee_page(
        &state.base_template,
        state.session.user.as_ref().unwrap(),
        rme,
    ))
}

pub async fn process(
    _: NewUserEmployeeRoute,
    state: StateWithSession,
    htmx: Option<HtmxRequest>,
    Form(body): Form<NewUserEmployeeBody>,
) -> RouteResult<impl IntoResponse> {
    match htmx {
        Some(HtmxRequest { boosted: true, .. }) | None => {
            let mut input = body.parse(&state).await?;
            input.request_token = generate_ids(40);

            let mut conn = state.pool.acquire().await?;
            request_employee_mapping(&mut conn, input).await?;

            Ok(Redirect::to_route(NewUserEmployeeRoute))
        }
        _ => unreachable!(),
    }
}

#[derive(serde::Deserialize)]
pub struct SelectedEmployeeQuery {
    #[serde(default)]
    id: Option<i32>,
}

pub async fn selected_employee_partial(
    _: NewUserEmployeeSelectedEmployeePartialRoute,
    state: StateWithSession,
    Query(q): Query<SelectedEmployeeQuery>,
    htmx: HtmxRequest,
) -> RouteResult<impl IntoResponse> {
    htmx.not_boosted_or_not_found("Halaman tidak ditemukan")?;

    let Some(id) = q.id else {
        return Ok(new_user_employee_select_employee_button_partial());
    };

    let mut conn = state.pool.acquire().await?;
    let employee = get_employee_with_department_and_supervisor_by_id(
        &mut conn,
        id,
        Some(crate::dto::GetEmployeeWithDepartmentAndSupervisorFilter {
            mapped_to_user: Some(false),
        }),
    )
    .await?
    .some_or_not_found(
        "Pegawai yang di pilih tidak ditemukan atau sudah terhubung dengan user lain",
    )?;

    Ok(new_user_employee_selected_employee_display_partial(
        state.session.user.as_ref().unwrap(),
        &employee,
        None,
    ))
}
