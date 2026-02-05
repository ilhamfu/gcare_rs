use maud::{html, Markup, PreEscaped};

use crate::{
    dto::{Department, EmployeeWithDepartmentAndSupervisor, UserForSession},
    server::route::{
        EmployeeUpdateDepartmentRoute, EmployeeUpdateSupervisorRoute, JsonEmployeeListRoute,
    },
    ui::{
        components::{button::Button, detail_card::DetailCard, input::SelectChoice},
        templates::BaseTemplate,
    },
};

use super::create_employee_detail_template;

fn create_change_supervisor_dialog(emp: &EmployeeWithDepartmentAndSupervisor) -> Markup {
    let mut v = Vec::new();
    v.push(emp.person_id);
    let supervisor = if let Some(ref sup) = emp.supervisor {
        v.push(sup.person_id);
        format!("{} - {}", sup.code, sup.person.name)
    } else {
        "-".to_owned()
    };

    let hyperscript = format!(
        r"init get createChoiceWithFetch('#new-supervisor-select','{}',{}) then set :search to it",
        JsonEmployeeListRoute,
        serde_json::to_string(&v).unwrap()
    );

    html! {
        dialog #change-supervisor-dialog
            .bg-transparent.h-full."open:grid"."open:content-start"

        {
            form.flex.flex-col.gap-y-2.bg-white.px-8.py-4.rounded-xl method="post" action=(EmployeeUpdateSupervisorRoute{employee_id:emp.person_id}) hx-boosts="true"{
                h1.font-bold.text-2xl { "Perubahan Supervisor" }
                div."h-0.5".bg-secondary-default{}
                div.grid."grid-cols-[auto_auto_auto]".grid-rows-auto.gap-x-4.gap-y-2.items-center
                    "_"=(hyperscript)
                {
                    span { "Pegawai" }
                    span { ":" }
                    span { (format!("{} - {}",emp.code,emp.person.name)) }
                    span { "Supervisor Lama" }
                    span { ":" }
                    span { (supervisor) }
                    span { "Supervisor Baru" }
                    span { ":" }
                    (SelectChoice::default()
                        .placeholder("Pilih supervisor baru")
                        .id("new-supervisor-select")
                        .name("new_supervisor_id")
                        .render(&[]))

                }
                div."h-0.5".bg-secondary-default{}
                .flex.gap-x-4.justify-between{
                    (Button::sm().secondary().button_type("button").hyperscript("on click call #change-supervisor-dialog's close()").render("Batal", None))
                    (Button::sm().primary().button_type("submit").render("Ubah", None))
                }
            }
        }
    }
}

fn create_change_department_dialog(
    dep_list: &[Department],
    emp: &EmployeeWithDepartmentAndSupervisor,
) -> Markup {
    html! {
        dialog #change-department-dialog
            .bg-transparent.h-full."open:grid"."open:content-start"

        {
            form.flex.flex-col.gap-y-2.bg-white.px-8.py-4.rounded-xl method="post" action=(EmployeeUpdateDepartmentRoute{employee_id:emp.person_id}) hx-boosts="true"{
                h1.font-bold.text-2xl { "Perubahan Departemen/Bagian" }
                div."h-0.5".bg-secondary-default{}
                div.grid."grid-cols-[auto_auto_auto]".grid-rows-auto.gap-x-4.gap-y-2.items-center
                    "_"="init call createChoice('#new-department-select')"
                {
                    span { "Pegawai" }
                    span { ":" }
                    span { (format!("{} - {}",emp.code,emp.person.name)) }
                    span { "Departemen Lama" }
                    span { ":" }
                    span { (format!("{} - {}",emp.department.code,emp.department.name)) }
                    span { "Departemen Baru" }
                    span { ":" }
                    (SelectChoice::default()
                        .placeholder("Pilih departemen baru")
                        .id("new-department-select")
                        .name("new_department_id")
                        .render(&dep_list
                            .iter()
                            .map(|item|(item.name.to_owned(),item.id.to_string()))
                            .collect::<Vec<_>>()))

                }
                div."h-0.5".bg-secondary-default{}
                .flex.gap-x-4.justify-between{
                    (Button::sm().secondary().button_type("button").hyperscript("on click call #change-department-dialog's close()").render("Batal", None))
                    (Button::sm().primary().button_type("submit").render("Ubah", None))
                }
            }
        }
    }
}

pub fn create_employee_detail_page(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    emp: EmployeeWithDepartmentAndSupervisor,
) -> Markup {
    let supervisor = if let Some(ref sup) = emp.supervisor {
        format!("{} - {}", sup.code, sup.person.name)
    } else {
        "-".to_owned()
    };
    let body = html! {
        .flex.flex-col.gap-y-2.px-4{
            .grid.grid-cols-3{
                .flex{
                    (DetailCard::lg().render("Departemen/Bagian",&format!("{} - {}",emp.department.code,emp.department.name)))
                    (Button::md().text().button_type("button").hyperscript("on click call #change-department-dialog's showModal() ").render("", Some(PreEscaped("icon"))))
                }
                .flex{
                    (DetailCard::lg().render("Supervisor",&supervisor))
                    (Button::md().text().button_type("button").hyperscript("on click call #change-supervisor-dialog's showModal() ").render("", Some(PreEscaped("icon"))))
                }
            }
        }

    };

    create_employee_detail_template(
        template,
        user,
        0,
        &format!("{}-{} | Pegawai", emp.person.name, emp.code),
        &emp,
        body,
        (),
    )
}
