use maud::{html, Markup};

use crate::{
    dto::EmployeeWithDepartment, server::route::PartialEmployeeListRoute,
    ui::components::input::SearchInput,
};

pub struct SelectEmployeeDialog;

impl SelectEmployeeDialog {
    pub fn create_dialog() -> Markup {
        let id = "employee-select-dialog";
        html! {
            dialog #(id) ."backdrop:bg-black/20".p-4.rounded-xl
                ."h-[90%]"."w-96".my-auto.ml-auto.mr-4.overflow-y-hidden
                hx-get=(PartialEmployeeListRoute)
                hx-trigger="load delay:1s,gcare:dialog:employee:fetch, input changed delay:500 from:find input[type=search]"
                hx-target="find [data-id=view]"
                hx-swap="innerHTML"

                "_"="init set :selected to []
                    on gcare:dialog:open(selected)
                        set :sender to sender
                        set :selected to selected 
                        send gcare:dialog:employee:fetch
                        call my showModal()
                        send gcare:dialog:opened to sender
                    on gcare:dialog:close call my close() send gcare:dialog:closed to the sender
                    on gcare:dialog:employee:unselect(id) send gcare:dialog:employee:unselect(id: id) to :sender then halt
                    on gcare:dialog:employee:select(label, id) send gcare:dialog:employee:select(label:label, id:id) to :sender then halt
                    on htmx:configRequest set the detail.parameters.selected to :selected"
            {
                div
                    {
                    (SearchInput::sm()
                        .name("q")
                        .placeholder("Cari Pegawai")
                        .render(None))
                }

                div.flex.flex-col.mt-4.group data-id="view" {}
            }
        }
    }
    pub fn partial(list: &[EmployeeWithDepartment], selected: &[EmployeeWithDepartment]) -> Markup {
        html! {
            .flex.flex-col."gap-y-2"."group-[.htmx-request]:hidden" {
                @if !selected.is_empty() {
                    ul.flex-1.overflow-y-auto .gap-y-2.flex.flex-col
                    "_"="on click tell the closest <li/> to the target
                            send gcare:dialog:employee:unselect(id: your @data-id)"
                    {
                        @for item in selected{
                            li data-id=(item.person_id) data-label=(item.person.name) {
                                button
                                    type="button"
                                    .w-full.border."border-secondary-default/80".shadow.p-2.gap-x-4.flex
                                    ."bg-secondary-default/50".rounded-xl
                                {
                                    (item.person.name)
                                }
                            }
                        }
                    }
                }

                ul.flex-1.overflow-y-auto
                    .gap-y-2.flex.flex-col
                    "_"="on click tell the closest <li[data-id]/> to the target
                            send gcare:dialog:employee:select(label: your @data-label, id: your @data-id)"
                {
                    @if list.is_empty() {
                        li{span.text-center {"Pegawai tidak ditemukan"}}

                    }@else{
                        @for item in list{
                            li data-id=(item.person_id) data-label=(item.person.name) {
                                button
                                    type="button"
                                    .w-full.border.border-grey-200.shadow.p-2.gap-x-4.flex
                                    .rounded-xl
                                {
                                    (item.person.name)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
