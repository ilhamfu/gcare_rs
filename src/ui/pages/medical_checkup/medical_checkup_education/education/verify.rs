use maud::{html, Markup, PreEscaped};

use crate::{
    dto::{MedicalCheckupWithPatien, UserForSession},
    server::route::EducationVerifyRoute,
    ui::{
        components::{
            button::Button,
            detail_card::DetailCard,
            icons::{SIGNATURE_ICON, VERIFY_ICON},
            input::Checkbox,
        },
        partials::SignatureDialog,
        templates::BaseTemplate,
    },
};

use super::EducationDisplay;

// pub fn create_education_verify_submit_partial(created_signature: Media) -> Markup {{{
pub fn create_education_verify_submit_partial(created_signature_id: i32) -> Markup {
    html! {
        .grid.grid-cols-2.gap-x-2.mb-4 #education-submit-button   {
            div.flex-1.grid.place-items-center{
                span {"Edukasi Telah Di Tanda Tangani"}
            }
            (Button::md().button_type("submit").render("Verifikasi Dokumen", None))
            input type="hidden" name="signature_media_id" value=(created_signature_id);
        }
    }
}
// }}}

// pub fn create_education_verify_page {{{
pub fn create_education_verify_page(
    template: &BaseTemplate,
    mc: &MedicalCheckupWithPatien,
    user: &Option<UserForSession>,
    token: &str,
    upload_url: &str,
    list: &[EducationDisplay],
) -> Markup {
    let body = html! {
        form #verify-educaiton-form
            method="post"
            action=(EducationVerifyRoute{medical_checkup:mc.code.to_owned()})
            class="flex flex-col gap-y-4 px-4 h-full overflow-hidden"
        {
            input type="hidden" value=(token) name="_token";
            .flex.flex-col.gap-y-4 {
                .flex.justify-between.items-center{
                    h2.font-bold.text-xl{"Verifikasi Edukasi"}
                }
            }
            .flex-1.flex.flex-col.py-2.gap-y-6.overflow-y-auto {
                @if list.is_empty(){
                    span { "Pasien tidak/belum memiliki edukasi yang perlu diverifikasi " }
                } @else {
                    @for (index,education) in list.iter().enumerate() {
                        .flex.flex-col.shadow.rounded-3xl {
                            .flex.bg-gray-50.justify-between.items-center.rounded-t-3xl{
                                .py-2 { span.font-bold.px-4.py-3.text-base { (education.topic) } }
                            }
                            .flex.px-4.py-3.items-center.gap-x-6{
                                .flex.px-2{
                                    (Checkbox::new().name("education_ids").id(&format!("select-education-{}",index)).value(&education.id.to_string()).render(true))
                                }
                                .flex-1.flex.flex-col.gap-y-3{
                                    .grid.grid-cols-5{
                                        (DetailCard::md().render("Pemberi Edukasi", &education.educator))
                                        (DetailCard::md().render("Penerima Edukasi", &education.recipient))
                                        (DetailCard::md().render("Metode Edukasi", &education.method))
                                        (DetailCard::md().render("Media Edukasi", &education.media))
                                        (DetailCard::md().render("Waktu Edukasi", &education.given_at))
                                    }
                                }
                            }
                        }
                    }
                }
            }
            .grid.grid-cols-2.gap-x-2.mb-4 #education-verify-submit-button "_"="on input from <input[type=checkbox][name=education_ids]/> if <input[type=checkbox][name=education_ids]:checked/>'s length > 0 then remove @disabled from #signature-button else add @disabled to #signature-button end"  {
                (Button::md().disabled(list.is_empty()).secondary().id("signature-button").hyperscript("on click call #signature-dialog's showModal()").render("Tanda Tangan", Some(PreEscaped(SIGNATURE_ICON))))
                (Button::md().disabled(true).render("Verifikasi", Some(PreEscaped(VERIFY_ICON))))
            }
        }

    };

    super::create_education_layout(
        template,
        mc,
        user,
        "Verifikasi Edukasi",
        body,
        (SignatureDialog::new(
            "#education-verify-submit-button",
            "outerHTML",
            upload_url,
        ),),
    )
}
// }}}
