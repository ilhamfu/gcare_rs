use axum::{body::Body, extract::State, http::StatusCode, response::IntoResponse};

use crate::{
    dto::delete_education_by_id,
    server::{
        route::EducationDeleteRoute, state::AppRepoState, util::htmx::HxTrigger, RouteResult,
    },
};

pub async fn process(
    EducationDeleteRoute { education }: EducationDeleteRoute,
    State(state): AppRepoState,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    delete_education_by_id(&mut conn, education).await?;
    Ok((
        StatusCode::NO_CONTENT,
        HxTrigger::event_only("gcare:reload"),
        Body::empty(),
    ))
}
