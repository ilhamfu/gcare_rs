use maud::{html, Markup, PreEscaped};

use crate::{
    dto::{
        enums::{EducationMedia, EducationMethod, EducationRecipientRelation},
        EducationDetail, MedicalCheckup, MedicalCheckupWithPatien, UserForSession,
    },
    server::route::{
        EducationCollectionRoute, EducationCreateManyRoute, EducationCreateRoute,
        EducationDeleteRoute, EducationVerifyRoute,
    },
    ui::{
        components::{
            button::{Button, ButtonLink},
            detail_card::DetailCard,
            icons::{DOCUMENT_ADD_ICON, EYE_ICON, MENU_ICON, VERIFY_ICON},
            input::RadioButton,
        },
        templates::BaseTemplate,
    },
};

pub struct EducationDisplay {
    pub id: i32,
    pub topic: String,
    pub description: String,
    pub verified: bool,
    pub educator: String,
    pub recipient: String,
    pub given_at: String,
    pub method: String,
    pub media: String,
}
impl From<&EducationDetail> for EducationDisplay {
    fn from(value: &EducationDetail) -> Self {
        Self {
            id: value.id,
            topic: value.topic.to_owned(),
            description: value.description.to_owned(),
            verified: value.verified_at.is_some(),
            educator: format!(
                "{} - {} - {}",
                value.educator.code, value.educator.person.name, value.educator.department.name
            ),
            recipient: {
                let mut res = if value.recipient_patient {
                    if matches!(value.recipient_relation, EducationRecipientRelation::Only) {
                        "Hanya Pasien"
                    } else {
                        "Pasien dan "
                    }
                } else {
                    ""
                }
                .to_owned();
                res.push_str(match value.recipient_relation {
                    EducationRecipientRelation::Only => "",
                    EducationRecipientRelation::Parent => "Orang Tua",
                    EducationRecipientRelation::Child => "Anak",
                    EducationRecipientRelation::Spouse => "Suami/Istri",
                    EducationRecipientRelation::Other => value
                        .recipient_other_relation
                        .as_deref()
                        .unwrap_or_default(),
                });

                match value.recipient_name {
                    None => {}
                    Some(ref item) => {
                        res.push_str(" - ");
                        res.push_str(item);
                    }
                };

                res
            },
            given_at: value
                .taken_at
                .format_localized("%A, %d %B %Y | %R", chrono::Locale::id_ID)
                .to_string(),
            method: match value.method {
                EducationMethod::Verbal => "Verbal",
                EducationMethod::Written => "Tertulis",
                EducationMethod::Demo => "Demonstrasi",
                EducationMethod::Other => value.other_method.as_deref().unwrap_or("-"),
            }
            .to_owned(),
            media: {
                let mut item = String::default();

                item.push_str(match value.media {
                    EducationMedia::None => "Tidak Ada",
                    EducationMedia::Leaflet => "Leaflet",
                    EducationMedia::AudioVisual => "Audio Visual",
                    EducationMedia::FlipSheet => "Lembar Balik",
                    EducationMedia::Other => value.other_media.as_deref().unwrap_or("-"),
                });

                item
            },
        }
    }
}

pub fn create_education_list_page(
    template: &BaseTemplate,
    mc: &MedicalCheckupWithPatien,
    user: &Option<UserForSession>,
    list: &[EducationDisplay],
) -> Markup {
    let body = html! {
        .h-full.overflow-x-hidden.flex.flex-col.bg-white.gap-y-6{
            .flex.flex-col.gap-y-4.px-4{
                .flex.justify-between.items-center{
                    h2 class="font-bold text-xl"{"Edukasi"}
                }
                form.flex.gap-x-2
                    #education-filter
                    hx-trigger="input, reload"
                    hx-get=(EducationCollectionRoute{medical_checkup:mc.code.to_owned()})
                    hx-swap="outerHTML" hx-target="#education-list"
                {
                    (RadioButton::new().name("verified").value("all").id("verified-all").label("Semua").render(true))
                    (RadioButton::new().name("verified").value("yes").id("verified-yes").label("Sudah Diverifikasi").render(false))
                    (RadioButton::new().name("verified").value("no").id("verified-no").label("Belum Diverifikasi").render(false))
                }
            }
            (create_education_list_partial(list))
            div class="grid grid-cols-8 gap-x-2 my-2 px-4"{
                div class="col-span-2"{
                    (ButtonLink::md().secondary().render("Verifikasi",&EducationVerifyRoute{medical_checkup:mc.code.to_owned()}.to_string(), Some(PreEscaped(VERIFY_ICON))))

                }
                div class="col-span-3"{
                    (ButtonLink::md().render("Tambah Edukasi Rutin",&EducationCreateManyRoute{medical_checkup:mc.code.to_owned()}.to_string(), Some(PreEscaped(DOCUMENT_ADD_ICON))))
                }
                div class="col-span-3"{
                    (ButtonLink::md().render("Tambah Edukasi",&EducationCreateRoute{medical_checkup:mc.code.to_owned()}.to_string(), Some(PreEscaped(DOCUMENT_ADD_ICON))))
                }
            }
        }
    };
    super::create_education_layout(template, mc, user, "Edukasi | GCare", body, ())
}

pub fn create_education_list_partial(list: &[EducationDisplay]) -> Markup {
    html! {
        ul.flex-1.flex.flex-col.px-4.py-3.gap-y-6.overflow-y-auto #education-list {
            @if list.is_empty(){
                li.text-center { "Pasien belum menerima Edkasi" }
            }@else{
                @for education in list {
                    li.flex.flex-col.shadow.rounded-3xl{
                        .flex.bg-gray-50.justify-between.items-center.rounded-t-3xl{
                            div { span.font-bold.px-4.py-3.text-base {(education.topic)} }
                            .text-white.font-bold.px-3.py-2.rounded-t-3xl."bg-alert-warning"[!education.verified]."bg-grey-600"[education.verified]{
                                span{ @if education.verified {"Sudah Diverifikasi"} @else {"Belum Diverifikasi"}}
                            }
                        }
                        .flex.px-4.py-3.items-center.gap-x-6{
                            .flex.px-2{
                                .w-6.h-6.text-tertiary-default.fill-current.stroke-current{ (PreEscaped(MENU_ICON)) }
                            }
                            .flex-1.flex.flex-col.gap-y-3{
                                .grid.grid-cols-3{
                                    (DetailCard::md().render("Pemberi Edukasi",&education.educator))
                                    (DetailCard::md().render("Penerima Edukasi",&education.recipient))
                                }
                                (DetailCard::md().render("Materi",&education.description))
                                .flex.items-center.justify-between.gap-x-2{
                                    span{(&education.given_at)}
                                    .flex.gap-x-4 {
                                        form method="POST"
                                            hx-boost="true"
                                            action=(EducationDeleteRoute{education:education.id})
                                        {
                                            (Button::sm().outline_danger().button_type("submit").render("Hapus Edukasi", None))
                                        }
                                        (ButtonLink::sm().outline().render("Detail", "#", Some(PreEscaped(EYE_ICON))))
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
