use maud::{Markup, Render};

use crate::{
    dto::{MedicalCheckupWithPatien, UserForSession},
    ui::{pages::create_medical_checkup_education_layout, templates::BaseTemplate, Postbody},
};

pub fn create_initial_study_layout(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    mc: &MedicalCheckupWithPatien,
    title: &str,
    body: Markup,
    pre_end: impl Into<Postbody>,
) -> Markup {
    create_medical_checkup_education_layout(template, mc, user, 0, body, pre_end)
}
