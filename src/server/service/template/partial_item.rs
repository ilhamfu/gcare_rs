use axum::response::IntoResponse;

use crate::{
    dto::get_education_template_by_id,
    server::{
        route::PartialEducationTemplateGetRoute,
        util::{htmx::HtmxRequest, session::StateWithSession},
        RouteResult,
    },
    ui::pages::{
        create_education_create_form_detail_partial,
        create_education_create_form_template_list_partial,
    },
    util::OptionExtension,
};

pub async fn partial(
    PartialEducationTemplateGetRoute { education_id }: PartialEducationTemplateGetRoute,
    hx_request: HtmxRequest,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let records = get_education_template_by_id(&mut conn, education_id)
        .await?
        .some_or_not_found("Template tidak ditemukan")?;

    Ok(match hx_request.target.as_deref().unwrap() {
        "template-list" => create_education_create_form_template_list_partial((&records).into()),
        "form-detail" => create_education_create_form_detail_partial(&records),
        _ => unreachable!(),
    })
}
