use maud::{html, Markup, Render};

use crate::{
    server::route::{
        EducationTemplateCreateRoute, PartialEducationTemplateGetRoute,
        PartialEducationTemplateListRoute,
    },
    ui::{
        components::{button::ButtonLink, detail_card::DetailCard, input::Input},
        pages::EducationTemplateDisplay,
        ExtraRender,
    },
};
pub struct TemplateSelectDialog {
    form_target: String,
}

impl TemplateSelectDialog {
    pub fn new(target: &str) -> Self {
        Self {
            form_target: target.to_owned(),
        }
    }
    pub fn partial(list: &[EducationTemplateDisplay]) -> Markup {
        html! {
            ul.gap-y-4.flex-1.flex.flex-col.gap-y-8 #template-dialog-list {
                @if list.is_empty() {
                    li{span.text-center {"Belum Ada Template yang Disimpan"}}
                }@else{
                    @for item in list{
                        li.shadow.flex.p-4.gap-x-4
                            data-template-id=(item.id) {
                            .self-center.mx-2.w-7.h-7.border-grey-600.border style="border-radius:99px"{}
                            .grid.grid-cols-5.gap-y-2.flex-1{
                                .col-span-2{
                                    (DetailCard::md().render("Nama Template", &item.title))
                                }
                                (DetailCard::md().render("Topik Edukasi", &item.topic))
                                (DetailCard::md().render("Metode Edukasi", &item.method))
                                (DetailCard::md().render("Media Edukasi", &item.media))
                            }
                            button.bg-gray-100.rounded-lg."hover:bg-grey-200".self-center
                            hx-get=(PartialEducationTemplateGetRoute{education_id:item.id})
                            {
                                .w-6.h-6.stroke-tertiary-default.m-2{ }
                            }
                        }
                    }
                }

            }
        }
    }
}

impl ExtraRender for TemplateSelectDialog {
    const RENDER_NAME: &'static str = "template-select-dialog";
}

impl Render for TemplateSelectDialog {
    fn render(&self) -> Markup {
        let (swap_target, swap_strategy) = match self.form_target.as_str() {
            "form-detail" => ("#form-detail ", "outerHTML"),
            "template-list" => ("#template-list ", "beforeend"),
            _ => {
                unreachable!();
            }
        };

        html! {
            dialog.absolute.top-0.my-8.right-0.mr-8
                ."w-1/2".pb-4.rounded-lg.h-full
                #template-select-dialog
                "_"="on close set #template-dialog-search's value to ''"
            {
                .px-3.py-2.max-h-full.flex.flex-col {
                    .flex.gap-x-2 {
                        .flex-1
                            hx-get=(PartialEducationTemplateListRoute)
                            hx-target="#template-dialog-list"
                            hx-trigger="load delay:1s,input changed delay:500 from:#template-dialog-search"
                            hx-include="#template-dialog-search"
                            hx-swap="outerHTML"{
                            (Input::md().id("template-dialog-search").name("q").placeholder("Cari Template").render(None , None))
                        }
                        (ButtonLink::md().render("Buat Template", &EducationTemplateCreateRoute.to_string(), None))
                    }

                    div.mt-8.flex-1 ."h-3/4".overflow-y-auto
                        hx-target=(swap_target)
                        hx-swap=(swap_strategy)
                    {
                        ul.gap-y-4.flex.flex-col #template-dialog-list{
                            li {span.text-center{"Mengambil Data Template"}}
                        }
                    }
                }
            }
        }
    }
}
