use axum::response::IntoResponse;
use maud::Render;

use crate::{
    server::{route::MedicalCheckupCollectionRoute, util::session::StateWithSession, RouteResult},
    ui::pages::create_medical_checkup_list_page,
};
pub async fn page(
    _: MedicalCheckupCollectionRoute,
    state: StateWithSession,
) -> RouteResult<impl IntoResponse> {
    Ok(create_medical_checkup_list_page(&state.base_template, &state.session.user).render())
}
