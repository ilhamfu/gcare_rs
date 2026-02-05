use axum::{extract::State, response::IntoResponse};
use axum_extra::extract::Query;
use serde::Deserialize;

use crate::{
    dto::get_all_education_templates,
    server::{route::PartialEducationTemplateListRoute, state::AppRepoState, RouteResult},
    ui::partials::TemplateSelectDialog,
};

#[derive(Debug, Deserialize)]
pub struct TemplateList {
    #[serde(default, rename = "q")]
    pub name: Option<String>,
}

pub async fn partial(
    _: PartialEducationTemplateListRoute,
    Query(template_list): Query<TemplateList>,
    State(state): AppRepoState,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let records =
        get_all_education_templates(&mut conn, &template_list.name.unwrap_or_default()).await?;

    Ok(TemplateSelectDialog::partial(
        &records.iter().map(Into::into).collect::<Vec<_>>(),
    ))
}
