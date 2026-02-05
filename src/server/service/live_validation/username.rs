use axum::{body::Body, extract::State, http::StatusCode, response::IntoResponse};
use axum_extra::extract::Form;
use serde_json::json;

use crate::{
    dto::is_user_with_username_exists,
    server::{
        route::{EmailIsNotExistsValidationRoute, UsernameIsNotExistsValidationRoute},
        state::AppRepoState,
        util::{htmx::HxTrigger, session::StateWithSession},
        RouteResult,
    },
};
#[derive(Debug, serde::Deserialize)]
pub struct UsernameIsNotExistsValidationBody {
    username: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct EmailIsNotExistsValidationBody {
    email: Option<String>,
}

pub async fn username_is_not_exists(
    _: UsernameIsNotExistsValidationRoute,
    State(state): AppRepoState,
    Form(body): Form<UsernameIsNotExistsValidationBody>,
) -> RouteResult<impl IntoResponse> {
    let Some(username) = body.username else {
        return Ok((
            StatusCode::NO_CONTENT,
            HxTrigger::single(
                "validationError",
                json!({
                    "name":"username",
                    "message":"Username tidak boleh kosong"
                }),
            ),
            Body::empty(),
        )
            .into_response());
    };

    let mut conn = state.pool.acquire().await?;
    if !is_user_with_username_exists(&mut conn, &username).await? {
        Ok((
            StatusCode::NO_CONTENT,
            HxTrigger::single(
                "validationOk",
                json!({
                    "name":"username"
                }),
            ),
            Body::empty(),
        )
            .into_response())
    } else {
        Ok((
            StatusCode::NO_CONTENT,
            HxTrigger::single(
                "validationError",
                json!({
                    "name":"username",
                    "message":"Username sudah digunakan"
                }),
            ),
            Body::empty(),
        )
            .into_response())
    }
}

pub async fn email_is_not_exists(
    _: EmailIsNotExistsValidationRoute,
    State(state): AppRepoState,
    Form(body): Form<EmailIsNotExistsValidationBody>,
) -> RouteResult<impl IntoResponse> {
    let Some(email) = body.email else {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            HxTrigger::single(
                "validationError",
                json!({
                    "name":"email",
                    "message":"Email tidak boleh kosong"
                }),
            ),
            Body::empty(),
        )
            .into_response());
    };

    let mut conn = state.pool.acquire().await?;
    if !is_user_with_username_exists(&mut conn, &email).await? {
        Ok((
            StatusCode::NO_CONTENT,
            HxTrigger::single(
                "validationOk",
                json!({
                    "name":"email"
                }),
            ),
            Body::empty(),
        )
            .into_response())
    } else {
        Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            HxTrigger::single(
                "validationError",
                json!({
                    "name":"email",
                    "message":"Email sudah digunakan"
                }),
            ),
            Body::empty(),
        )
            .into_response())
    }
}
