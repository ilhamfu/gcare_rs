use axum_extra::routing::TypedPath;
use maud::{html, Markup, PreEscaped};

use crate::{
    dto::{EmployeeMappingRequestWithEmployee, EmployeeWithDepartment, User},
    server::route::{
        NewUserEmployeeRoute, NewUserEmployeeSelectedEmployeePartialRoute,
        ValidateEmployeeMappingRequestRoute,
    },
    ui::{
        components::{button::Button, icons::WHATSAPP_ICON, input::Checkbox},
        gender_to_icon,
        partials::SelectEmployeeDialog,
        templates::BaseTemplate,
    },
};
pub fn create_new_user_employee_page(
    template: &BaseTemplate,
    user: &User,
    employee: Option<EmployeeMappingRequestWithEmployee>,
) -> Markup {
    template.auth_template().render(
        "User Baru | Pegawai | GCare",
        html! {
            div .w-96.h-full.grid.grid-cols-1.grid-rows-1{
                @if let Some(send) = employee {
                    (new_user_employee_selected_employee_display_partial(user,&send.employee, Some(&send.request_token)))
                }@else{
                    (new_user_employee_select_employee_button_partial())
                    (SelectEmployeeDialog::create_dialog())
                }
            }
        },
        (),
    )
}

pub fn new_user_employee_select_employee_button_partial() -> Markup {
    html! {
        .flex.flex-col
            hx-get=(NewUserEmployeeSelectedEmployeePartialRoute)
            hx-trigger="gcare:dialog:employee:select"
            hx-vals="js:{id:event.detail.id}"
            hx-swap="outerHTML"
        {
            div
                #employee-select
                "_"="on click from <button[role=switch]/> send gcare:dialog:open(selected:<[name=dep]/>'s value) to #employee-select-dialog
                    on gcare:dialog:employee:select(detail) 
                        send gcare:employee:fetch
                        send gcare:dialog:close to #employee-select-dialog"
            {
                button type="button"
                    role="switch"
                    .border.border-grey-600.bg-white.px-3.flex.items-center.gap-x-2
                    .py-2.rounded-lg.text-sm
                {
                    span data-as="label" { "Pilih Pegawai" }
                }
            }
        }
    }
}
pub fn new_user_employee_selected_employee_display_partial(
    user: &User,
    employee: &EmployeeWithDepartment,
    confirmation_send: Option<&str>,
) -> Markup {
    html! {
        .flex.flex-col.justify-between #selected-employee{
            .flex.flex-col."gap-y-4".bg-white.shadow-lg.rounded-md.p-2 {
                .shadow-lg.rounded-md.px-2.py-4.text.font-bold.bg-primary-default.text-white.text-center{
                    h1 { "Anda akan mengaitkan akun ini ke pegawai" }
                }
                .flex.flex-col.gap-y-2{
                    .grid."grid-cols-auto gap-x-4"{
                        div.col-span-2.grid.grid-cols-subgrid {
                            span.font-semibold {"No Pegawai"}
                            span { (employee.code) }
                        }
                        div.col-span-2.grid.grid-cols-subgrid {
                            span.font-semibold {"Nama"}
                            div.flex.gap-x-2 {
                                span { (employee.person.name) }
                                .w-4.h-4 {
                                    (gender_to_icon(&employee.person.sex))
                                }
                            }
                        }
                        div.col-span-2.grid.grid-cols-subgrid {
                            span.font-semibold {"Departemen"}
                            span { (employee.department.code) " - " (employee.department.name) }
                        }
                    }
                }
                @if confirmation_send.is_none() {
                    div id="change-button-wrapper" hx-get=(NewUserEmployeeSelectedEmployeePartialRoute) hx-target="#selected-employee" hx-trigger="click" hx-swap="outerHTML" {
                        (Button::sm().secondary().button_type("button").render("Pilih Akun Lain", None))
                    }
                }
            }

            @if let Some(confirmation_url) = confirmation_send {
                .flex.flex-col."gap-y-4".bg-white.shadow-lg.rounded-md.p-2 {
                    .bg-green-700.text-white.font-bold.text-center.p-4.rounded-md{
                        "Permintaan Pemetaan sudah Di Kirim"
                    }
                    a.bg-green-500.text-white.font-bold.rounded-md.px-4.py-2.flex.gap-x-4.items-center
                    href=(format_wa_url(user, employee,confirmation_url))
                    {
                        .w-5.h-5.fill-white{
                            (PreEscaped(WHATSAPP_ICON))
                        }
                        span{"Konfirmasi Ke Admin"}
                    }
                }

            }@else{
                form
                    #confirm-form
                    .flex.flex-col."gap-y-4".bg-white.shadow-lg.rounded-md.p-2.border.border-grey-200
                    action=(NewUserEmployeeRoute)
                    method="POST"
                    hx-boost="true"
                    hx-disable-elt="#change-button-wrapper"
                    "_"="on htmx:beforeRequest if not #confirm's checked then alert('centang dulu dong') then halt end"

                {
                    input type="hidden" name="employee_id" value=(employee.person_id);
                    (Checkbox::new()
                        .id("confirm").name("confirm")
                        .label("Data yang saya pliih sudah benar")
                        .value("true")
                        .render(false))
                    (Button::md().primary().button_type("submit").render("Kirim Verifikasi", None))
                }
            }

        }
    }
}

fn format_wa_url(user: &User, employee: &EmployeeWithDepartment, token: &str) -> String {
    let base_url = "https://gcare.com";
    let token_url = ValidateEmployeeMappingRequestRoute
        .with_query_params([("token", token)])
        .to_string();
    let message = format!(
        r#"Izin melakukan pemetaan user dengan 
*Username* : {}
*Email* : {}
ke pegawai dengan detail
*Kode* : {}
*Nama* : {}
Mohon dikonfirmasi di menggunakan link berikut:
```{base_url}{token_url}```"#,
        user.username, user.email, employee.code, employee.person.name
    );

    let phone = "6282184048846";
    let payload = serde_html_form::to_string([("phone", phone), ("text", &message)]).unwrap();

    format!("https://api.whatsapp.com/send?{payload}")
}
