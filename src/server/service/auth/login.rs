use axum::response::IntoResponse;

use crate::{
    dto::body_parser::{login::LoginBody, BodyParser as _},
    server::{
        route::{LoginRoute, NewUserRoute},
        util::{
            csrf::{CsrfForm, CsrfToken},
            redirect_or_back::RedirectOrBack,
            session::StateWithSession,
        },
        RouteResult,
    },
    ui::pages::create_login_page,
};

pub async fn page(
    _: LoginRoute,
    token: CsrfToken,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    state.not_logged_in()?;
    Ok(create_login_page(&state.base_template, token.token()))
}
pub async fn process(
    _: LoginRoute,
    state: StateWithSession,
    redir_util: RedirectOrBack,
    CsrfForm(form): CsrfForm<LoginBody>,
) -> RouteResult<impl IntoResponse> {
    state.not_logged_in()?;

    let parsed_input = form.parse(&state).await?;
    state.set_user(parsed_input.user.id).await.unwrap();

    Ok(redir_util.redirect_to(NewUserRoute))
}
