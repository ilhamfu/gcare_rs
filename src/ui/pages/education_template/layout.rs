use maud::{html, Markup, Render};

use crate::{
    dto::UserForSession,
    ui::{pages::create_medical_checkup_education_layout, templates::BaseTemplate, Postbody},
};

pub fn create_education_template_layout(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    title: &str,
    body: impl Render,
    pre_end: impl Into<Postbody>,
) -> Markup {
    // create_medical_checkup_education_layout(template, mc, user, active, body, preend)
    // template
    //     .dashboard(("GCare", "Template Edukasi"), user)
    //     .page("Tambah Template Edukasi", "Template Edukasi")
    //     .render(title, body, pre_end)
    //     .render()
    html! {}
}
