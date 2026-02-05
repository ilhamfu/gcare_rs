use maud::{html, Markup, PreEscaped, Render};
mod medical_checkup_education;

pub use medical_checkup_education::*;

use crate::{
    dto::{MedicalCheckupWithPatien, UserForSession},
    server::route::InitialStudyRoute,
    ui::{components::icons::EDUCATION_ICON, templates::BaseTemplate, Postbody},
};

pub fn create_medical_checkup_list_page(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
) -> Markup {
    html! {}
}

pub fn create_medical_checkup_detail_paage(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    mc: &MedicalCheckupWithPatien,
    pre_end: impl Into<Postbody>,
) -> Markup {
    html! {}
}
