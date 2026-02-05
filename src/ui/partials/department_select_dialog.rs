use maud::{html, Markup};

use crate::{
    dto::Department, server::route::PartialDepartmentListRoute, ui::components::input::Input,
};

pub struct SelectDepartmentDialog;

impl SelectDepartmentDialog {
    pub fn create_dialog() -> Markup {
        let id = "department-select-dialog";
        let search_placeholder = "Cari Departemen";

        html! {
            dialog #(id) ."backdrop:bg-black/20".p-4.rounded-xl
                .overflow-y-hidden.border.border-grey-600
                ."h-[90%]"."w-96".my-auto.ml-auto.mr-4

                hx-get=(PartialDepartmentListRoute)
                hx-trigger="load delay:1s, gcare:dialog:department:fetch, input changed delay:500 from:find [name=q]"
                hx-include="find [name=q]"
                hx-indicator="find [data-id=view]"
                hx-target="find [data-id=view]"
                hx-swap="innerHTML"

                "_"="init set :selected to []
                    on gcare:dialog:open(selected) 
                        set :sender to sender 
                        set :selected to selected
                        send gcare:dialog:department:fetch
                        call my showModal()
                        send gcare:dialog:opened to sender
                    on gcare:dialog:close call my close() send gcare:dialog:closed to the sender
                    on gcare:dialog:department:unselect(id) send gcare:dialog:department:unselect(id: id) to :sender then halt
                    on gcare:dialog:department:select(label, id) send gcare:dialog:department:select(label:label, id:id) to :sender then halt
                    on htmx:configRequest set the detail.parameters.selected to :selected"
            {
                div {
                    (Input::md()
                        .input_type("search")
                        .name("q")
                        .placeholder(search_placeholder)
                        .render(None , None))
                }
                div.flex.flex-col.mt-4.group data-id="view" {}
            }
        }
    }
    pub fn partial(list: &[Department], selected: &[Department]) -> Markup {
        html! {
            .flex.flex-col."gap-y-2"."group-[.htmx-request]:hidden" {
                @if !selected.is_empty() {
                    ul.flex-1.overflow-y-auto .gap-y-2.flex.flex-col
                    "_"="on click tell the closest <li/> to the target
                            send gcare:dialog:department:unselect(id: your @data-id)"
                    {
                        @for item in selected{
                            li data-id=(item.id) data-label=(item) {
                                button
                                    type="button"
                                    .w-full.border."border-secondary-default/80".shadow.p-2.gap-x-4.flex
                                    ."bg-secondary-default/50".rounded-xl
                                {
                                    (item)
                                }
                            }
                        }
                    }
                }

                ul.flex-1.overflow-y-auto
                    .gap-y-2.flex.flex-col
                    "_"="on click tell the closest <li[data-id]/> to the target
                            send gcare:dialog:department:select(label: your @data-label, id: your @data-id)"
                {
                    @if list.is_empty() {
                        li{span.text-center {"Belum Ada Departemen yang Disimpan"}}

                    }@else{
                        @for item in list{
                            li data-id=(item.id) data-label=(item) {
                                button
                                    type="button"
                                    .w-full.border.border-grey-200.shadow.p-2.gap-x-4.flex
                                    .rounded-xl
                                {
                                    (item)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
