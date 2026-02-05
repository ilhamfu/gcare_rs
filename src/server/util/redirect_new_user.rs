use std::convert::Infallible;

use axum::{
    extract::Request,
    response::{IntoResponse, Redirect, Response},
};
use tower::Service;

use crate::server::route::{AxumToRoute, DashboardRoute, NewUserRoute};

use super::{
    redirect_or_back::RedirectOrBack,
    session::{StateWithSession, UserRole},
};

pub async fn redirect_new_user(
    state: StateWithSession,
    req: Request,
    mut next: axum::middleware::Next,
) -> Result<Response, Infallible> {
    if state
        .session
        .user
        .as_ref()
        .is_some_and(|ur| ur.roles.contains(&UserRole::NewUser.to_string()))
    {
        return Ok(Redirect::to_route(NewUserRoute).into_response());
    }

    next.call(req).await
}
pub async fn new_user_only(
    state: StateWithSession,
    red: RedirectOrBack,
    req: Request,
    mut next: axum::middleware::Next,
) -> Result<Response, Infallible> {
    if let Err(err) = state.logged_in() {
        return Ok(err.into_response());
    }
    if state
        .session
        .user
        .as_ref()
        .is_some_and(|ur| !ur.roles.contains(&UserRole::NewUser.to_string()))
    {
        return Ok(red.redirect_to(DashboardRoute).into_response());
    }

    next.call(req).await
}
