use axum::response::{IntoResponse, Redirect};

use crate::server::{
    route::{AxumToRoute, LoginRoute, LogoutRoute},
    util::session::StateWithSession,
    RouteResult,
};

pub async fn process(_: LogoutRoute, state: StateWithSession) -> RouteResult<impl IntoResponse> {
    state.logged_in()?;

    state.clear_user().await?;

    Ok(Redirect::to_route(LoginRoute))
}
