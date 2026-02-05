use axum::response::IntoResponse;

use crate::{
    server::{
        route::MedicalCheckupDetailRoute,
        util::session::{StateWithSession, UserRole},
        RouteResult,
    },
    ui::pages::create_medical_checkup_detail_paage,
};

use super::get_medical_checkup;

pub async fn page(
    MedicalCheckupDetailRoute { medical_checkup }: MedicalCheckupDetailRoute,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    state.is_roles_or(UserRole::Employee)?;

    let medical_checkup = get_medical_checkup(&state, &medical_checkup).await?;

    let Some(item) = medical_checkup else {
        panic!()
    };

    Ok(create_medical_checkup_detail_paage(
        &state.base_template,
        &state.session.user,
        &item,
        (),
    ))
}
