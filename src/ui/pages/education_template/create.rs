use maud::{html, Markup};

use crate::{
    dto::UserForSession,
    server::route::EducationTemplateCreateRoute,
    ui::{
        components::{
            button::Button,
            input::{Input, Select, TextArea},
            input_wrapper::InputWrapper,
        },
        pages::EDUCATION_MEDIA_LIST,
        templates::BaseTemplate,
    },
};

pub fn create_education_template_create_form_page(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    csrf: &str,
) -> Markup {
    let body = html! {
        form #education-template-form
            method="POST"
            action=(EducationTemplateCreateRoute)
            hx-boost="true"
            class="flex flex-col gap-y-6 pb-4 h-full w-full overflow-y-auto overflow-x-hidden"{
            input type="hidden" value=(csrf) name="_token"
            .flex.flex-col.gap-y-4 {
                .flex.justify-between.items-center{
                    h2.font-bold.text-xl{"Tambah Template Edukasi"}
                }
                div class="flex flex-col gap-y-4" #form-create {
                    div class="flex justify-between items-center"{
                        h2 class="font-bold text-xl"{"Topik dan Penjelasan"}
                    }
                    div class="grid grid-cols-1"{
                        (InputWrapper::md().label("Judul Template").label_for("title").render(
                            Input::md().name("title").id("title").placeholder("Judul Template Edukasi")
                                .render(None, None)
                        ))
                    }
                    div class="grid grid-cols-6 gap-x-4"
                        "_"="on input from #method
                                if #method's selectedOptions[0].value == 'other' then
                                    remove @disabled from #other-method
                                else
                                    add @disabled to #other-method
                                    set #other-method's value to ''
                                end"{
                        div class="col-span-4"{
                            (InputWrapper::md().label("Topik Edukasi").label_for("topic").render(
                                Input::md().name("topic").id("topic").placeholder("Topik Edukasi")
                                    .render(None, None)
                            ))
                        }
                        div class="col-span-1"{
                            (InputWrapper::md().label("Metode Edukasi").label_for("method").render(
                                Select::md().name("method").id("method")
                                    .render(&[("verbal","Verbal"),("written","Tertulis"),("demo","Demonstrasi"),("other","Lainnya")], None)
                            ))
                        }
                        div class="col-span-1"{
                            (InputWrapper::md().label("Metode Lain").label_for("other-method").render(
                                Input::md().name("other_method").id("other-method").placeholder("Metode Lain")
                                    .disabled(true)
                                    .render(None, None)
                            ))
                        }
                    }
                    div class="grid grid-cols-3 gap-x-4"
                        "_" = "on input from #media
                                    if #media's selectedOptions[0].value is 'other' then 
                                        remove @disabled from #other-media
                                    else
                                        add @disabled to #other-media
                                        set #other-media's value to ''
                                    end
            
                                    if #media's selectedOptions[0].value is 'none' then 
                                        add @disabled to #media-code
                                        set #media-code's value to ''
                                    else
                                        remove @disabled from #media-code
                                    end "{
                        (InputWrapper::md().label("Media").label_for("media").render(
                            Select::md().name("media").id("media")
                                .render(&EDUCATION_MEDIA_LIST, Some("none"))
                        ))

                        (InputWrapper::md().label("Media Lain").label_for("other-media").render(
                            Input::md().name("other_media").id("other-media").placeholder("Metode Lain")
                                .disabled(true)
                                .render(None, None)
                        ))

                        (InputWrapper::md().label("Kode Media").label_for("media_code").render(
                            Input::md().name("media_code").id("media-code").placeholder("Kode Media")
                                .disabled(true)
                                .render(None, None)
                        ))
                    }
                    div {
                        (InputWrapper::md().label("Deskripsi").label_for("description").render(
                            TextArea::md().name("description").id("description").placeholder("Deskripsi")
                                .render(None,None)
                        ))
                    }
                }
            }
            (Button::md().name("submit").button_type("submit").render("Simpan", None))
        }
    };

    super::create_education_template_layout(
        template,
        user,
        "Tambah Template Edukasi | GCare",
        body,
        (),
    )
}
