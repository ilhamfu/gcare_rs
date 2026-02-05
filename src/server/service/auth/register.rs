use axum::response::{IntoResponse, Redirect};

use crate::{
    dto::{
        body_parser::{register::RegisterBody, BodyParser},
        create_user_from_register,
    },
    server::{
        route::RegisterRoute,
        util::{
            csrf::{CsrfForm, CsrfToken},
            session::StateWithSession,
        },
        RouteResult,
    },
    ui::pages::create_register_page,
};

pub async fn page(
    _: RegisterRoute,
    token: CsrfToken,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    state.not_logged_in()?;

    Ok(create_register_page(&state.base_template, token.token()))
}

pub async fn process(
    _: RegisterRoute,
    state: StateWithSession,
    CsrfForm(body): CsrfForm<RegisterBody>,
) -> RouteResult<impl IntoResponse> {
    state.not_logged_in()?;

    let input = body.parse(&state).await?;
    let mut conn = state.pool.begin().await?;
    let created_user_id = create_user_from_register(&mut conn, input).await?;
    conn.commit().await?;

    state.set_user(created_user_id).await?;

    Ok(Redirect::to("/"))
}
