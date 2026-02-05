use maud::{html, Markup, Render};

use crate::{
    dto::{EmployeeWithDepartmentAndSupervisor, UserForSession},
    server::route::{
        EmployeeDetailRoute, EmployeeListRoute, EmployeeMappingRequestRoute, EmployeeScheduleRoute,
    },
    ui::{components::subsidebar_link::create_subsidebar, templates::BaseTemplate, Postbody},
};

pub fn create_employee_template(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    active: u8,
    title: &str,
    page_title: (&str, &str),
    body: impl Render,
    pre_end: impl Into<Postbody>,
) -> Markup {
    let subsidebar = [
        (EmployeeListRoute.to_string(), "Daftar Pegawai", active == 0),
        (EmployeeListRoute.to_string(), "Tambah", active == 1),
        (
            EmployeeMappingRequestRoute.to_string(),
            "Pemetaan Pegawai",
            active == 2,
        ),
    ];
    let body = html!(
        div class="grid grid-cols-[196px,1fr] grid-rows-1 h-full"{
            (create_subsidebar(&subsidebar))
            (body)
        }
    );
    template
        .employee_management(user)
        .render(title, body, pre_end)
}

pub fn create_employee_detail_template(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    active: u8,
    title: &str,
    emp: &EmployeeWithDepartmentAndSupervisor,
    body: impl Render,
    pre_end: impl Into<Postbody>,
) -> Markup {
    // let subsidebar = [
    //     (
    //         EmployeeDetailRoute {
    //             employee_id: emp.person_id,
    //         }
    //         .to_string(),
    //         "Detail Pegawai",
    //         active == 0,
    //     ),
    //     (
    //         EmployeeScheduleRoute {
    //             employee_id: emp.person_id,
    //         }
    //         .to_string(),
    //         "Jadwal Pegawai",
    //         active == 1,
    //     ),
    // ];
    // let body = html!(
    //     div class="grid grid-cols-[196px,1fr] grid-rows-1 h-full"{
    //         (create_subsidebar(&subsidebar))
    //         (body)
    //     }
    // );
    // template
    //     .dashboard(("GCare", "Kepegawaian"), user)
    //     .page(&emp.person.name, &emp.code)
    //     .employee_management(0)
    //     .render(title, body, pre_end)
    html! {}
}
