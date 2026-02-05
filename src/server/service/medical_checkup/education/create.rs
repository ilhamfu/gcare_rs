use axum::response::{IntoResponse, Redirect};
use maud::Render;

use crate::{
    dto::{
        body_parser::{education::EducationCreateBody, BodyParser},
        create_education_for_medical_checkup, get_medical_checkup_id_by_code,
    },
    server::{
        route::{
            AxumToRoute, EducationCollectionRoute, EducationCreateRoute, InitialStudyCreateRoute,
        },
        service::medical_checkup::{get_medical_checkup, is_initial_study_exist},
        util::{
            csrf::{CsrfForm, CsrfToken},
            session::StateWithSession,
        },
        RouteResult,
    },
    ui::pages::create_education_create_form_detail_page,
    util::OptionExtension,
};

pub async fn page(
    EducationCreateRoute { medical_checkup }: EducationCreateRoute,
    state: StateWithSession,
    csrf: CsrfToken,
) -> RouteResult<impl IntoResponse> {
    let med_check = get_medical_checkup(&state, &medical_checkup)
        .await?
        .some_or_not_found("Halaman tidak ditemukan")?;
    if !is_initial_study_exist(&state, med_check.id).await? {
        return Err(Redirect::to_route(InitialStudyCreateRoute {
            medical_checkup: medical_checkup.to_owned(),
        })
        .into());
    };
    Ok(create_education_create_form_detail_page(
        &state.base_template,
        &med_check,
        &state.session.user,
        csrf.token(),
    )
    .render())
}

pub async fn process(
    EducationCreateRoute { medical_checkup }: EducationCreateRoute,
    state: StateWithSession,
    CsrfForm(form): CsrfForm<EducationCreateBody>,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let med_check = get_medical_checkup_id_by_code(&mut conn, &medical_checkup)
        .await?
        .some_or_not_found("Halaman tidak ditemukan")?;

    if !is_initial_study_exist(&state, med_check).await? {
        return Err(Redirect::to_route_with_previous_uri(
            InitialStudyCreateRoute {
                medical_checkup: medical_checkup.to_owned(),
            },
            Some(&state.original_url),
        )
        .into());
    }

    let input = form.parse(&state).await?;

    create_education_for_medical_checkup(&mut conn, med_check, input).await?;

    Ok(Redirect::to_route(EducationCollectionRoute {
        medical_checkup,
    }))
}
