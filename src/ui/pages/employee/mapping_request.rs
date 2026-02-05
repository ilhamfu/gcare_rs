use maud::{html, Markup, PreEscaped};

use crate::{
    dto::{EmployeeMappingRequestWithUserAndEmployee, UserForSession},
    server::route::{
        EmployeeMappingRequestAcceptRoute, EmployeeMappingRequestRejectRoute,
        EmployeeMappingRequestRoute,
    },
    ui::{
        components::{
            button::Button,
            icons::{EMPLOYEE_GROUP_ICON, EMPLOYEE_ID_ICON, LINK_ICON},
            input::SearchInput,
        },
        gender_to_icon,
        partials::SelectDepartmentDialog,
        templates::BaseTemplate,
    },
};

use super::create_employee_template;

pub fn create_employee_mapping_request_page(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    searched_token: Option<&str>,
    list: &[EmployeeMappingRequestWithUserAndEmployee],
) -> Markup {
    let body = html! {
        .flex.flex-col.gap-y-4.bg-white.mr-4 {
            form.flex.gap-x-2
                hx-get=(EmployeeMappingRequestRoute)
                hx-trigger="input changed from:find [name=token] delay:750ms"
                hx-include="#employee-selected"
                hx-target="#employee-list"
                hx-swap="outerHTML"
                hx-push-url="true"
                #search-form
            {
                .flex.gap-x-2{
                    div.relative hx-disinherit = "*" {
                        button.border.border-grey-600.rounded-md type="button" "_"="on click tell the next <dialog/> call your show()"{
                            span {"Hello Wolrd"}
                        }

                        input type="hidden" name="status" value="";

                        dialog.absolute.top-0.left-0.m-0
                        "_"=""
                        {
                            button type="button" "_"="on click log 'hello world'" { "This Is Nother Thes" }
                        }
                    }
                }
                .ml-auto{
                    (SearchInput::sm()
                        .name("token")
                        .id("search")
                        .placeholder("Cari Token")
                        .render(searched_token))

                }
            }
            .flex.flex-col.gap-y-2.scroll-pb-8.pb-8.overflow-y-auto {
                div
                    .flex.flex-col.gap-y-2 {
                    h1.text-lg.font-semibold {"List Pegawai"}
                    (create_employee_mapping_list_partial(list))
                }
            }
        }
        (SelectDepartmentDialog::create_dialog())
    };
    create_employee_template(
        template,
        user,
        2,
        "Daftar Pegawai",
        ("Pegawai", "Daftar Pegawai"),
        body,
        (),
    )
}

pub fn create_employee_mapping_list_partial(
    list: &[EmployeeMappingRequestWithUserAndEmployee],
) -> Markup {
    html!(
    ul.flex.flex-col.gap-y-2.bg-white.border-grey-400.oveflow-y-auto #employee-list
    {
        @for emp in list {
            li.flex.gap-x-2.shadow-xl.rounded-lg.bg-white.employee-list__item{
                .bg-secondary-default.w-2{}
                .flex.flex-col.p-2 {
                    h1.font-bold.text-lg.py-2.flex.items-center.gap-x-2 {
                        div { (emp.employee.person.name) }
                        div.w-4.h-4 { (gender_to_icon(&emp.employee.person.sex)) }
                    }
                    .flex.text-sm.gap-x-4.font-semibold{
                        .flex.gap-x-2 {
                            .w-5.h-5 { (PreEscaped(EMPLOYEE_ID_ICON)) }
                            h2 {(emp.employee.code)}
                        }
                        .flex.gap-x-2 {
                            .w-5.h-5 { (PreEscaped(EMPLOYEE_GROUP_ICON)) }
                            h2 {(emp.employee.department.code) "-" (emp.employee.department.name)}
                        }
                        .flex.gap-x-2 {
                            .w-5.h-5 { (PreEscaped(LINK_ICON)) }
                            h2 {(emp.request_token) "(" ( emp.user.username ) ")"}
                        }

                    }
                }
                @match emp.accepted {
                    Some(true)=>{},
                    Some(false)=>{},
                    None=>{
                        .flex.gap-x-2.ml-auto."gap-x-2"."self-center".px-4 hx-disinherit="*"{
                            div
                                hx-post=(EmployeeMappingRequestAcceptRoute{id:emp.user_id}) {
                                (Button::sm().button_type("button").primary()
                                    .render("Terima", None))
                            }
                            div hx-post=(EmployeeMappingRequestRejectRoute{id:emp.user_id}) {
                                (Button::sm().button_type("button").secondary()
                                    .render("Tolak", None))
                            }
                        }
                    }

                }
            }
        }
    }
    )
}
