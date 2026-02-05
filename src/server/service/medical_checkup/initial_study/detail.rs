use axum::response::IntoResponse;

use crate::{
    dto::get_initial_study_by_medical_checkup_id,
    server::{
        route::{InitialStudyCreateRoute, InitialStudyRoute},
        service::medical_checkup::get_medical_checkup,
        util::session::StateWithSession,
        RouteResult,
    },
    ui::pages::create_initial_study_detail_page,
    util::OptionExtension,
};

pub async fn page(
    InitialStudyRoute { medical_checkup }: InitialStudyRoute,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    let med_check = get_medical_checkup(&state, &medical_checkup)
        .await?
        .some_or_not_found("Halaman tidak ditemukan")?;

    let mut conn = state.pool.acquire().await?;
    let study = get_initial_study_by_medical_checkup_id(&mut conn, med_check.id)
        .await?
        .some_or_redirect_to(
            InitialStudyCreateRoute {
                medical_checkup: medical_checkup.to_owned(),
            },
            Some(&state.original_url.0),
        )?;

    Ok(create_initial_study_detail_page(
        &state.base_template,
        &state.session.user,
        &med_check,
        &study,
    ))
}
