use maud::{html, Markup};

use crate::{dto::UserForSession, ui::templates::BaseTemplate};

pub fn create_employee_mapping_request_list_page(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
) -> Markup {
    let body = html! {};
    template.employee_management(user).render("Judul", body, ())
}
