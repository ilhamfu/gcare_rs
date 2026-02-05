pub mod employee;

use axum::response::{IntoResponse, Redirect};

use crate::{
    dto::is_valid_employee_mapping_request_exists_by_user_id,
    server::{
        route::{AxumToRoute, NewUserEmployeeRoute, NewUserRoute},
        util::session::StateWithSession,
        RouteResult,
    },
    ui::pages::create_new_user_page,
};

pub async fn page(_: NewUserRoute, state: StateWithSession) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    if is_valid_employee_mapping_request_exists_by_user_id(
        &mut conn,
        state.session.user_id.unwrap(),
    )
    .await?
    {
        return Ok(Redirect::to_route(NewUserEmployeeRoute).into_response());
    }

    Ok(create_new_user_page(&state.base_template).into_response())
}
