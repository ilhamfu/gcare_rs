use axum::response::{IntoResponse, Redirect};

use crate::{
    dto::{
        body_parser::{education_template::EducationTemplateCreateBody, BodyParser},
        create_education_template,
    },
    server::{
        route::{AxumToRoute, EducationTemplateCreateRoute},
        util::{
            csrf::{CsrfForm, CsrfToken},
            session::StateWithSession,
        },
        RouteResult,
    },
    ui::pages::create_education_template_create_form_page,
};

pub async fn page(
    _: EducationTemplateCreateRoute,
    csrf: CsrfToken,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    Ok(create_education_template_create_form_page(
        &state.base_template,
        &state.session.user,
        csrf.token(),
    ))
}

pub async fn process(
    _: EducationTemplateCreateRoute,
    state: StateWithSession,
    CsrfForm(form): CsrfForm<EducationTemplateCreateBody>,
) -> RouteResult<impl IntoResponse> {
    let input = form.parse(&state).await?;
    let mut conn = state.pool.acquire().await?;
    create_education_template(&mut conn, input).await?;
    Ok(Redirect::to_route(EducationTemplateCreateRoute))
}
