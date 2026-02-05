use axum::response::{IntoResponse, Redirect};

use crate::{
    dto::{
        body_parser::{education::EducationVerifyBody, BodyParser},
        create_media_from_temporary_media, get_all_education, verify_educations,
    },
    server::{
        route::{AxumToRoute, EducationCollectionRoute, EducationVerifyRoute},
        service::medical_checkup::get_medical_checkup,
        util::{
            csrf::{CsrfForm, CsrfToken},
            file_upload::media_types::signature_file::SignatureFile,
            session::StateWithSession,
        },
        RouteResult,
    },
    ui::pages::create_education_verify_page,
    util::OptionExtension,
};

pub async fn page(
    EducationVerifyRoute { medical_checkup }: EducationVerifyRoute,
    state: StateWithSession,
    csrf: CsrfToken,
) -> RouteResult<impl IntoResponse> {
    let mc = get_medical_checkup(&state, &medical_checkup)
        .await?
        .some_or_not_found("Halaman tidak ditemukan")?;

    let mut conn = state.pool.acquire().await?;
    let educations = get_all_education(
        &mut conn,
        crate::dto::GetAllEducationFilter {
            verified: Some(false),
            medical_checkup_id: mc.id,
        },
    )
    .await?
    .iter()
    .map(Into::into)
    .collect::<Vec<_>>();

    Ok(create_education_verify_page(
        &state.base_template,
        &mc,
        &state.session.user,
        csrf.token(),
        &state
            .generate_media_url::<SignatureFile>(&mut conn, "signature")
            .await?,
        &educations,
    ))
}

pub async fn process(
    EducationVerifyRoute { medical_checkup }: EducationVerifyRoute,
    state: StateWithSession,
    CsrfForm(form): CsrfForm<EducationVerifyBody>,
) -> RouteResult<impl IntoResponse> {
    let result = form.parse(&state).await?;

    let mut trans = state.pool.begin().await?;

    let created_media = create_media_from_temporary_media(
        &mut trans,
        result.signature_media.id,
        state
            .upload_file
            .move_to_permanent(&result.signature_media)
            .await?,
    )
    .await?;

    verify_educations(
        &mut trans,
        crate::dto::EducationVerfiyInput {
            education_ids: result.education_ids,
            signature_media_id: created_media.id,
            verified_by_id: result.verified_by_id,
        },
    )
    .await?;

    trans.commit().await?;

    Ok(Redirect::to_route(EducationCollectionRoute {
        medical_checkup,
    }))
}
