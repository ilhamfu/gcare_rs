use maud::{html, Markup};

use crate::{
    dto::{EmployeeWithDepartmentAndSupervisor, UserForSession},
    server::route::EmployeeListRoute,
    ui::{
        components::input::{Checkbox, Input},
        gender_to_icon,
        partials::SelectDepartmentDialog,
        templates::BaseTemplate,
    },
};

use super::create_employee_template;

pub fn create_employee_list_page(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    excluded_list: &[EmployeeWithDepartmentAndSupervisor],
    list: &[EmployeeWithDepartmentAndSupervisor],
) -> Markup {
    let body = html! {
        .flex.flex-col.gap-y-4.bg-white.mr-4 {
            form.flex.gap-x-2
                hx-get=(EmployeeListRoute.to_string())
                hx-trigger="gcare:employee:fetch, input changed from:find [name=q] delay:750ms"
                hx-include="#employee-selected"
                hx-target="#employee-list"
                hx-swap="outerHTML"
                hx-push-url="true"
                #search-form
            {
                div
                    #department-filter
                    "_"="on click from <button[role=switch]/> send gcare:dialog:open(selected:<[name=dep]/>'s value) to #department-select-dialog
                        on gcare:dialog:department:unselect(detail) 
                            tell the first <[data-as=label]/> in me put 'Semua Departemen' into you
                            tell the first <[data-as=value]/> in me set your value to '-1'
                            send gcare:employee:fetch
                            send gcare:dialog:close to #department-select-dialog
                        on gcare:dialog:department:select(detail) 
                            tell the first <[data-as=label]/> in me put detail.label into you
                            tell the first <[data-as=value]/> in me set your value to detail.id
                            send gcare:employee:fetch
                            send gcare:dialog:close to #department-select-dialog"
                {
                    button type="button"
                        role="switch"
                        .border.border-grey-600.bg-white.px-3.flex.items-center.gap-x-2
                        .py-2.rounded-lg.text-sm
                    {
                        span data-as="label" { "Semua Departemen" }
                    }
                    input type="hidden" name="dep" value="-1" data-as="value";
                }

                .ml-auto{
                    (Input::sm()
                        .name("q")
                        .id("search")
                        .placeholder("Cari Pegawai")
                        .required(false)
                        .render(None,None))

                }
            }
            .flex.flex-col.gap-y-2.scroll-pb-8.pb-8.overflow-y-auto {
                div
                    .flex.flex-col.gap-y-2
                    ."has-[#employee-selected:empty]:has-[#employee-unselected:empty]:hidden"
                    ."has-[#employee-selected:empty]:has-[#employee-unselected:empty]:mb-4"
                {
                    .flex.justify-between{
                        h1.text-lg.font-semibold {"Pilihan"}
                        p { "Aksi" }
                    }
                    ul
                        .flex.flex-col.gap-y-2.bg-white.border-grey-400 #employee-selected
                        ."empty:hidden"
                        "_"="on input
                            if target is in me then
                                set :el to closest .employee-list__item to target then remove :el
                                put :el at the end of #employee-unselected
                                send gcare:employee:fetch to #search-form
                            end
                            "
                    {
                        @for emp in excluded_list {
                            li.flex.gap-x-2.shadow-xl.rounded-lg.bg-white.employee-list__item{
                                .bg-secondary-default.w-2{}
                                .flex.items-center{
                                    (Checkbox::new()
                                        .id(&format!("selected-{}",emp.person_id))
                                        .name("exclude")
                                        .value(&emp.person_id.to_string()).render(true))
                                }
                                .flex.flex-col.p-2{
                                    h1.font-bold.text-lg.py-2.flex.items-center.gap-x-2 {
                                        div { (emp.person.name) }
                                        div.w-4.h-4 { (gender_to_icon(&emp.person.sex)) }
                                    }
                                    .flex.text-sm.gap-x-4.font-semibold{
                                        h2 {(emp.code)}
                                        h2 {(emp.department.code) "-" (emp.department.name)}

                                    }
                                }
                            }
                        }
                    }
                    ul
                        ."empty:hidden"
                        .flex.flex-col.gap-y-2.bg-white.border-grey-400 #employee-unselected
                    {}
                }
                div
                    .flex.flex-col.gap-y-2 {
                    h1.text-lg.font-semibold {"List Pegawai"}
                    (create_employee_list_partial(list))
                }
            }
        }
        (SelectDepartmentDialog::create_dialog())
    };
    create_employee_template(
        template,
        user,
        0,
        "Daftar Pegawai",
        ("Pegawai", "Daftar Pegawai"),
        body,
        (),
    )
}

pub fn create_employee_list_partial(list: &[EmployeeWithDepartmentAndSupervisor]) -> Markup {
    html!(
    ul.flex.flex-col.gap-y-2.bg-white.border-grey-400.oveflow-y-auto #employee-list
    "_"="
        on input
            if target is in me then
                set :el to closest .employee-list__item to target then remove :el
                put :el at the end of #employee-selected
                send gcare:employee:fetch to #search-form
            end
        on htmx:beforeSwap set #employee-unselected's innerHTML to ''
            "
    {
        @for emp in list {
            li.flex.gap-x-2.shadow-xl.rounded-lg.bg-white.employee-list__item{
                .bg-secondary-default.w-2{}
                .flex.items-center{
                    (Checkbox::new()
                        .id(&format!("selected-{}",emp.person_id))
                        .name("exclude")
                        .value(&emp.person_id.to_string()).render(false))
                }
                .flex.flex-col.p-2 {
                    h1.font-bold.text-lg.py-2.flex.items-center.gap-x-2 {
                        div { (emp.person.name) }
                        div.w-4.h-4 { (gender_to_icon(&emp.person.sex)) }
                    }
                    .flex.text-sm.gap-x-4.font-semibold{
                        h2 {(emp.code)}
                        h2 {(emp.department.code) "-" (emp.department.name)}

                    }
                }
            }
        }
    }
    )
}
