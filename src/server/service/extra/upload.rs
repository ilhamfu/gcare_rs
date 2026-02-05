use axum::{response::IntoResponse, Json};
use axum_extra::extract::Multipart;
use chrono::Local;
use sqlx::Acquire as _;

use crate::{
    dto::{
        create_temporary_media, get_media_upload_url_by_id_and_session,
        mark_media_upload_url_as_used,
    },
    server::{
        route::UploadRoute,
        util::{htmx::HtmxRequest, session::StateWithSession},
        RouteResult,
    },
    ui::pages::create_education_verify_submit_partial,
    util::OptionExtension,
};

pub async fn process(
    UploadRoute { upload_url }: UploadRoute,

    htmx: HtmxRequest,
    state: StateWithSession,
    mult: Multipart,
) -> RouteResult<impl IntoResponse> {
    let mut conn = state.pool.acquire().await?;
    let url = get_media_upload_url_by_id_and_session(
        &mut conn,
        upload_url.to_owned(),
        state.session.id.to_owned(),
    )
    .await?
    .some_or_not_found("Upload url tidak ditemukan")?;
    let files = state
        .upload_file
        .process_multipart(&url.media_type, mult)
        .await?;

    let mut trans = conn.begin().await.unwrap();

    let mut file_ids = Vec::new();
    for i in files {
        let id = create_temporary_media(&mut trans, i).await?;
        file_ids.push(id)
    }

    mark_media_upload_url_as_used(&mut trans, &url.id, Local::now()).await?;

    trans.commit().await.unwrap();

    if let Some(target) = htmx.target.as_deref() {
        let id = *(file_ids.first().ok_or_else(|| {
            crate::server::errors::Error::from(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "input is not found",
            ))
        })?);

        match target {
            "education-verify-submit-button" => {
                Ok(create_education_verify_submit_partial(id).into_response())
            }
            _ => Err(
                std::io::Error::new(std::io::ErrorKind::NotFound, "Target form not exists").into(),
            ),
        }
    } else {
        Ok(Json(file_ids).into_response())
    }
}
