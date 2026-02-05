use axum::response::{IntoResponse, Redirect};
use maud::Render;

use crate::{
    dto::{
        body_parser::{initial_study::InitialStudyBody, BodyParser},
        create_initial_study_for_medical_checkup, get_medical_checkup_id_by_code,
        is_initial_study_with_medical_checkup_id_is_exists,
    },
    server::{
        route::{AxumToRoute, InitialStudyCreateRoute, InitialStudyRoute},
        service::medical_checkup::{get_medical_checkup, is_initial_study_exist},
        util::{
            csrf::{CsrfForm, CsrfToken},
            session::StateWithSession,
        },
        RouteResult,
    },
    ui::pages::create_initial_study_create_page,
    util::OptionExtension,
};

pub async fn page(
    InitialStudyCreateRoute { medical_checkup }: InitialStudyCreateRoute,
    state: StateWithSession,
    token: CsrfToken,
) -> RouteResult<impl IntoResponse> {
    state.is_roles_or(crate::server::util::session::UserRole::Employee)?;

    let med_check = get_medical_checkup(&state, &medical_checkup)
        .await?
        .some_or_not_found("Perawatan Tidak Ditemukan")?;

    if is_initial_study_exist(&state, med_check.id).await? {
        return Err(crate::server::errors::Error::Redirect(Redirect::to_route(
            InitialStudyRoute {
                medical_checkup: medical_checkup.to_owned(),
            },
        )));
    }

    Ok(create_initial_study_create_page(
        &state.base_template,
        &state.session.user,
        &med_check,
        token.token(),
    )
    .render())
}

pub async fn process(
    InitialStudyCreateRoute { medical_checkup }: InitialStudyCreateRoute,
    state: StateWithSession,
    CsrfForm(form): CsrfForm<InitialStudyBody>,
) -> RouteResult<impl IntoResponse> {
    state.is_roles_or(crate::server::util::session::UserRole::Employee)?;
    let mut conn = state.pool.acquire().await.unwrap();

    let medical_checkup_id = get_medical_checkup_id_by_code(&mut conn, &medical_checkup)
        .await?
        .some_or_not_found("Halaman tidak ditemukan")?;
    if is_initial_study_with_medical_checkup_id_is_exists(&mut conn, medical_checkup_id)
        .await
        .unwrap()
    {
        return Err(crate::server::errors::Error::Redirect(Redirect::to_route(
            InitialStudyRoute {
                medical_checkup: medical_checkup.to_owned(),
            },
        )));
    };

    let input = form.parse(&state).await?;
    create_initial_study_for_medical_checkup(&mut conn, medical_checkup_id, input).await?;

    Ok(Redirect::to_route(InitialStudyCreateRoute {
        medical_checkup,
    }))
}
