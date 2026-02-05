use maud::{html, Markup, PreEscaped};

use crate::{
    dto::{EducationTemplate, MedicalCheckupWithPatien, UserForSession},
    server::route::{EducationCreateManyRoute, EducationCreateRoute},
    ui::{
        components::{
            button::Button,
            detail_card::DetailCard,
            icons::TRASH_ICON,
            input::{Checkbox, DateTimeInput, Input, Radio, Select, TextArea},
            input_wrapper::InputWrapper,
        },
        pages::{DIFFICULTY_LIST, EDUCATION_MEDIA_LIST, REQIUREMENT_LIST},
        partials::TemplateSelectDialog,
        templates::BaseTemplate,
    },
};

pub struct EducationTemplateDisplay {
    pub id: i32,
    pub title: String,
    pub topic: String,
    pub method: String,
    pub media: String,
}

impl From<&EducationTemplate> for EducationTemplateDisplay {
    fn from(value: &EducationTemplate) -> Self {
        Self {
            id: value.id,
            topic: value.topic.to_owned(),
            title: value.title.to_owned(),
            method: match value.method {
                crate::dto::enums::EducationMethod::Verbal => "Verbal",
                crate::dto::enums::EducationMethod::Written => "Tertulis",
                crate::dto::enums::EducationMethod::Demo => "Demonstrasi",
                crate::dto::enums::EducationMethod::Other => {
                    value.other_method.as_deref().unwrap_or("-")
                }
            }
            .to_owned(),
            media: {
                let mut item = String::default();

                item.push_str(match value.media {
                    crate::dto::enums::EducationMedia::None => "Tidak Ada",
                    crate::dto::enums::EducationMedia::Leaflet => "Leaflet",
                    crate::dto::enums::EducationMedia::AudioVisual => "Audio Visual",
                    crate::dto::enums::EducationMedia::FlipSheet => "Lembar Balik",
                    crate::dto::enums::EducationMedia::Other => {
                        value.other_media.as_deref().unwrap_or("-")
                    }
                });

                item
            },
        }
    }
}

// create_education_create_form_detail_partial {{{
pub fn create_education_create_form_detail_partial(education: &EducationTemplate) -> Markup {
    html! {
        div class="flex flex-col gap-y-4" #form-detail {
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
                            .render(None, Some(&education.topic))
                    ))
                }
                div class="col-span-1"{
                    (InputWrapper::md().label("Metode Edukasi").label_for("method").render(
                        Select::md().name("method").id("method")
                            .render(&[("verbal","Verbal"),("written","Tertulis"),("demo","Demonstrasi"),("other","Lainnya")], Some(&education.method.to_string()))
                    ))
                }
                div class="col-span-1"{
                    (InputWrapper::md().label("Metode Lain").label_for("other-method").render(
                        Input::md().name("other_method").id("other-method").placeholder("Metode Lain")
                            .disabled(!matches!(education.method,crate::dto::enums::EducationMethod::Other))
                            .render(None,education.other_method.as_deref())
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
                        .render(&[("none","Tidak Ada"),("leaflet","Leaflet"),("flip_sheet","Lembar Balik"),("audio_visual","Audio/Visual"),("other","Lainnya")], Some(&education.media.to_string()))
                ))

                (InputWrapper::md().label("Media Lain").label_for("other-media").render(
                    Input::md().name("other_media").id("other-media").placeholder("Metode Lain")
                        .disabled(!matches!(education.media,crate::dto::enums::EducationMedia::Other))
                        .render(None,education.other_media.as_deref())
                ))

                (InputWrapper::md().label("Kode Media").label_for("media_code").render(
                    Input::md().name("media_code").id("media-code").placeholder("Kode Media")
                        .disabled(matches!(education.media,crate::dto::enums::EducationMedia::None))
                        .render(None,education.media_code.as_deref())
                ))
            }
            div {
                (InputWrapper::md().label("Deskripsi").label_for("description").render(
                    TextArea::md().name("description").id("description").placeholder("Deskripsi")
                        .render(None, Some(&education.description))
                ))
            }
        }
    }
}
// }}}

// create_education_create_form_detail_page {{{
pub fn create_education_create_form_detail_page(
    template: &BaseTemplate,
    mc: &MedicalCheckupWithPatien,
    user: &Option<UserForSession>,
    csrf: &str,
) -> Markup {
    let body = html! {
        form #create-education-form
            method="POST"
            action=(EducationCreateRoute{medical_checkup:mc.code.to_owned()})
            hx-boost="true"
            class="flex flex-col gap-y-6 pb-4 h-full w-full overflow-y-auto overflow-x-hidden"{
            input type="hidden" value=(csrf) name="_token"
            .flex.flex-col.gap-y-4 {
                .flex.justify-between.items-center{
                    h2.font-bold.text-xl{"Edukasi Pasien"}
                }
                .grid.grid-cols-3.gap-x-4{
                    (InputWrapper::md()
                        .label_for("taken-at")
                        .label("Tanggal Dan Waktu Edukasi")
                        .render(DateTimeInput::md()
                            .date_id("taken-at-date")
                            .date_name("taken_at_date")
                            .time_id("taken-at-time")
                            .time_name("taken_at_time")
                            .render()
                    ))
                    (DetailCard::lg()
                        .render(
                            "Pemberi Edukasi",
                            &user.as_ref()
                                .and_then(|us|us.person.as_ref())
                                .and_then(|us|us.employee_name_and_department())
                                .unwrap()))
                }
                .flex.gap-x-4
                        "_" = "
                                on input 
                                    if #recipient-patient's checked then 
                                        remove @disabled from #recipient-relation-patient-only
                                    else
                                        add @disabled to #recipient-relation-patient-only
                                        set rice to the <input[name='recipient-relation']:checked:not(#recipient-relation-patient-only)/>
                                        if no rice then
                                            set can_rice to the first <input[name='recipient-relation']:not(#recipient-relation-patient-only)/>
                                            set can_rice's checked to true
                                        end
                                    end
                                    if #recipient-relation-patient-only's checked then
                                        add @disabled to #recipient-name
                                        set #recipient-name's value to ''
                                    else
                                        remove @disabled from #recipient-name
                                    end
                                    if #recipient-relation-other's checked then
                                        remove @disabled from #recipient-other-relation
                                    else
                                        add @disabled to #recipient-other-relation
                                        set #recipient-other-relation's value to ''
                                    end"
                {
                    div {
                        (InputWrapper::md().label("Penerima Edukasi").label_for("recipient-patient").render(
                            html!{
                                .flex.gap-x-8.py-3{
                                    (Checkbox::new().id("recipient-patient").name("recipient_patient")
                                        .value("true").label("Pasien")
                                        .render(true))
                                    (Radio::new().id("recipient-relation-patient-only").name("recipient_relation")
                                        .disabled(false)
                                        .value("patient_only").label("Hanya Pasien")
                                        .render(true))
                                    (Radio::new().id("recipient-relation-parent").name("recipient_relation")
                                        .value("parent").label("Orang Tua")
                                        .render(false))
                                    (Radio::new().id("recipient-relation-child").name("recipient_relation")
                                        .value("child").label("Anak")
                                        .render(false))
                                    (Radio::new().id("recipient-relation-spouse").name("recipient_relation")
                                        .value("spouse").label("Suami/Istri")
                                        .render(false))
                                    (Radio::new().id("recipient-relation-other").name("recipient_relation")
                                        .value("other").label("Lainnya")
                                        .render(false))
                                }
                            }
                        ))
                    }
                    .flex-1.grid.grid-cols-2.gap-x-4{
                        (InputWrapper::md().label("Penerima Lain").label_for("recipient-other-relation").render(
                            Input::md().name("recipient_other_relation").id("recipient-other-relation").placeholder("Penerima Lainnya")
                                .disabled(true)
                                .render(None, None)
                        ))
                        (InputWrapper::md().label("Nama Penerima").label_for("recipient-name").render(
                            Input::md().name("recipient_name").id("recipient-name").placeholder("Nama Penerima")
                                .disabled(true)
                                .render(None, None)
                        ))
                    }
                }

                div class="flex flex-col gap-y-4" {
                    div class="flex justify-between items-center"{
                        h2 class="font-bold text-xl"{"Topik dan Penjelasan"}
                        (Button::md().hyperscript("on click call #template-select-dialog's showModal()").render("Pilih Template",None))
                    }
                    .flex.flex-col.gap-y-4 #form-detail{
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
            }
            .flex.flex-col.gap-y-4 {
                h2 class="text-lg font-bold"{"Hambatan dan Kebutuhan Edukasi"}
                (InputWrapper::md().label_for("education-difficulty-0").label("Hambatan").render(
                    html!{
                        .grid.grid-cols-4.gap-x-4.gap-y-2.py-3 {
                            @for (index,item) in DIFFICULTY_LIST.iter().enumerate(){
                                (Checkbox::new().name("education_difficulty").id(&format!("education-difficulty-{index}",)).value(item).label(item).render(false))
                            }
                        }
                    }
                ))

                (InputWrapper::md().label_for("eductaion-requirement-0").label("Kebutuhan").render(
                    html!{
                        .grid.grid-cols-4.gap-x-4.gap-y-2.py-3 {
                            @for (index,item) in REQIUREMENT_LIST.iter().enumerate(){
                                (Checkbox::new().name("education_requirement").id(&format!("education-requirement-{index}",)).value(item).label(item).render(false))
                            }
                        }
                    }
                ))
            }
            (Button::md().name("submit").value("single").button_type("submit").render("Simpan", None))
        }
    };

    super::create_education_layout(
        template,
        mc,
        user,
        "Tambah Edukasi | GCare",
        body,
        (TemplateSelectDialog::new("form-detail"),),
    )
}
// }}}

pub fn create_education_create_form_template_list_partial(
    education: EducationTemplateDisplay,
) -> Markup {
    html! {
        li.shadow.flex.p-4.gap-x-4 {
            input type="hidden" name="template_ids" value=(education.id);
            .self-center.mx-2.w-7.h-7.border-grey-600.border style="border-radius:99px"{}
            .grid.grid-cols-5.gap-y-2.flex-1{
                .col-span-2{
                    (DetailCard::md().render("Nama Template", &education.title))
                }
                (DetailCard::md().render("Topik Edukasi", &education.topic))
                (DetailCard::md().render("Metode Edukasi", &education.method))
                (DetailCard::md().render("Media Edukasi", &education.media))
            }
            button type="button" .bg-gray-100.rounded-lg."hover:bg-grey-200".self-center {
                .w-6.h-6.m-2.text-red-400.text-xl.text-alert-negative.stroke-current{ (PreEscaped(TRASH_ICON)) }
            }
        }
    }
}

// create_education_create_form_template_page {{{
pub fn create_education_create_form_template_page(
    template: &BaseTemplate,
    mc: &MedicalCheckupWithPatien,
    user: &Option<UserForSession>,
    csrf: &str,
) -> Markup {
    let hs = PreEscaped(
        r#"
        on htmx:beforeSwap
            if <input[name=template_id]/>'s length == 0 then 
                set my innerHTML to ''
            end
        on click
            remove the closest <li/> to the target
            if <input[name=template_ids]/>'s length == 0 then 
                set my innerHTML to <template#empty-template-list/>'s innerHTML
            end
        "#,
    );
    let body = html! {
        form #initial-study-form
            method="POST"
            action=(EducationCreateManyRoute{medical_checkup:mc.code.to_owned()})
            hx-boost="true"
            class="flex flex-col gap-y-6 pb-4 h-full w-full overflow-y-auto overflow-x-hidden"{
            input type="hidden" value=(csrf) name="_token"
            .flex.flex-col.gap-y-4 {
                .flex.justify-between.items-center{
                    h2.font-bold.text-xl{"Edukasi"}
                }
                .grid.grid-cols-3.gap-x-4{
                    (InputWrapper::md()
                        .label_for("taken-at")
                        .label("Tanggal Dan Waktu Pengkajian")
                        .render(DateTimeInput::md()
                            .date_id("taken-at-date").date_name("taken_at_date")
                            .time_id("taken-at-time").time_name("taken_at_time")
                            .render()
                    ))
                    (DetailCard::lg()
                        .render(
                            "Pemberi Edukasi",
                            &user.as_ref()
                                .and_then(|us|us.person.as_ref())
                                .and_then(|us|us.employee_name_and_department())
                                .unwrap()))
                }
                .flex.gap-x-4
                    "_" = "on input
                                    if #recipient-patient's checked then 
                                        remove @disabled from #recipient-relation-patient-only
                                    else
                                        add @disabled to #recipient-relation-patient-only
                                        set rice to the <input[name='recipient-relation']:checked:not(#recipient-relation-patient-only)/>
                                        if no rice then
                                            set can_rice to the first <input[name='recipient-relation']:not(#recipient-relation-patient-only)/>
                                            set can_rice's checked to true
                                        end
                                    end
                                    if #recipient-relation-patient-only's checked then
                                        add @disabled to #recipient-name
                                        set #recipient-name's value to ''
                                    else
                                        remove @disabled from #recipient-name
                                    end
                                    if #recipient-relation-other's checked then
                                        remove @disabled from #recipient-other-relation
                                    else
                                        add @disabled to #recipient-other-relation
                                        set #recipient-other-relation's value to ''
                                    end"
                {
                    div {
                        (InputWrapper::md().label("Penerima Edukasi").label_for("recipient-patient").render(
                            html!{
                                .flex.gap-x-8.py-3{
                                    (Checkbox::new().id("recipient-patient").name("recipient_patient")
                                        .value("true").label("Pasien")
                                        .render(true))
                                    (Radio::new().id("recipient-relation-patient-only").name("recipient_relation")
                                        .disabled(false)
                                        .value("patient_only").label("Hanya Pasien")
                                        .render(true))
                                    (Radio::new().id("recipient-relation-parent").name("recipient_relation")
                                        .value("parent").label("Orang Tua")
                                        .render(false))
                                    (Radio::new().id("recipient-relation-child").name("recipient_relation")
                                        .value("child").label("Anak")
                                        .render(false))
                                    (Radio::new().id("recipient-relation-spouse").name("recipient_relation")
                                        .value("spouse").label("Suami/Istri")
                                        .render(false))
                                    (Radio::new().id("recipient-relation-other").name("recipient_relation")
                                        .value("other").label("Lainnya")
                                        .render(false))
                                }
                            }
                        ))
                    }
                    .flex-1.grid.grid-cols-2.gap-x-4{
                        (InputWrapper::md().label("Penerima Lain").label_for("recipient-other-relation").render(
                            Input::md().name("recipient_other_relation").id("recipient-other-relation").placeholder("Penerima Lainnya")
                                .disabled(true)
                                .render(None, None)
                        ))
                        (InputWrapper::md().label("Nama Penerima").label_for("recipient-name").render(
                            Input::md().name("recipient_name").id("recipient-name").placeholder("Nama Penerima")
                                .disabled(true)
                                .render(None, None)
                        ))
                    }
                }

                div class="flex-1 flex flex-col gap-y-4"{
                    div class="flex justify-between items-center"{
                        h2 class="font-bold text-xl"{"Topik dan Penjelasan"}
                        (Button::md().hyperscript("on click call #template-select-dialog's showModal()").render("Pilih Template",None))
                    }
                    ul.flex.flex-col #template-list "_"=(hs) {
                        ll.text-center { "Silhkan pilih edukasi yang akan di tambahkan" }
                    }
                    template #empty-template-list {
                        ll.text-center { "Silhkan pilih edukasi yang akan di tambahkan" }
                    }
                }
            }
            .flex.flex-col.gap-y-4 {
                h2 class="text-lg font-bold"{"Hambatan dan Kebutuhan Edukasi"}
                (InputWrapper::md().label_for("education-difficulty-0").label("Hambatan").render(
                    html!{
                        .grid.grid-cols-4.gap-x-4.gap-y-2.py-3 {
                            @for (index,item) in DIFFICULTY_LIST.iter().enumerate(){
                                (Checkbox::new().name("education_difficulty").id(&format!("education-difficulty-{index}",)).value(item).label(item).render(false))
                            }
                        }
                    }
                ))

                (InputWrapper::md().label_for("eductaion-requirement-0").label("Kebutuhan").render(
                    html!{
                        .grid.grid-cols-4.gap-x-4.gap-y-2.py-3 {
                            @for (index,item) in REQIUREMENT_LIST.iter().enumerate(){
                                (Checkbox::new().name("education_requirement").id(&format!("education-requirement-{index}",)).value(item).label(item).render(false))
                            }
                        }
                    }
                ))
            }
            (Button::md().button_type("submit").render("Simpan", None))
        }
    };

    super::create_education_layout(
        template,
        mc,
        user,
        "Tambah Edukasi | GCare",
        body,
        (TemplateSelectDialog::new("template-list"),),
    )
}
//  }}}
