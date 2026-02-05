use maud::Markup;

use crate::{
    dto::{MedicalCheckupWithPatien, UserForSession},
    ui::{pages::create_medical_checkup_education_layout, templates::BaseTemplate, Postbody},
};

pub fn create_education_layout(
    template: &BaseTemplate,
    mc: &MedicalCheckupWithPatien,
    user: &Option<UserForSession>,
    title: &str,

    body: Markup,
    pre_end: impl Into<Postbody>,
) -> Markup {
    create_medical_checkup_education_layout(template, mc, user, 1, body, ())
}
