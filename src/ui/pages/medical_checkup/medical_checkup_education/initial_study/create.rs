pub static REQIUREMENT_LIST: [&str; 11] = [
    "Asuhan Medis",
    "Asuhan Gizi",
    "Hand Hygiene",
    "Asuhan Keperawatan",
    "Pendaftaran dan Admisi",
    "Rohani",
    "Pengobatan",
    "Rehabilitasi",
    "Prosedure & Perawatan",
    "Manajemen Nyeri",
    "Penggunaan Alat Medis",
];
pub static DIFFICULTY_LIST: [&str; 15] = [
    "Gangguan Pedengaran",
    "Gangguan Penglihatan",
    "Gangguan Bicara",
    "Gangguan Emosi",
    "Gangguan Fisik & Kognitif",
    "Motivasi Buruk/Kurang",
    "Memory Hilang",
    "Fisik Lemah",
    "Alkoholik",
    "Perokok Aktif",
    "Perokok Pasif",
    "Bahasa",
    "Takut",
    "Tidak Tertarik",
    "Tidak Nyaman",
];

pub static EDUCATION_LIST: [(&str, &str); 7] = [
    ("elementary", "SD"),
    ("junior_high", "SMP"),
    ("senior_high", "SMA"),
    ("diploma", "Diploma"),
    ("bachelor", "Sarjana"),
    ("master", "Pasca Sarjana"),
    ("other", "Lainnya"),
];

pub static LITERATURE_ABILITY: [(&str, &str); 3] =
    [("good", "Baik"), ("mid", "Kurang Baik"), ("worst", "Buruk")];

use maud::{html, Markup};

use crate::{
    dto::{MedicalCheckupWithPatien, UserForSession},
    ui::{
        components::{
            button::Button,
            detail_card::DetailCard,
            icons::SAVE_ICON,
            input::{Checkbox, DateTimeInput, Input, Radio, Select},
            input_wrapper::InputWrapper,
        },
        templates::BaseTemplate,
    },
};

pub fn create_initial_study_create_page(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    mc: &MedicalCheckupWithPatien,
    csrf: &str,
) -> Markup {
    let body = html! {
        form #initial-study-form
            method="POST"
            hx-boost="true"
            class="flex flex-col gap-y-6 pb-4 h-full"{
            input type="hidden" value=(csrf) name="_token";
            .flex.justify-between.items-center{
                h2.font-bold.text-xl{"Kajian Awal Kebutuhan Edukasi"}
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
                            "Pengkaji",
                            &user.as_ref()
                                .and_then(|us|us.person.as_ref())
                                .and_then(|us|us.employee_name_and_department())
                                .unwrap()))
            }
            .flex.flex-col.gap-y-6.overflow-y-auto {
                .flex.flex-col.gap-y-4{
                    .flex.flex-col.gap-y-4 {
                        h2.text-lg.font-bold { "Kesediaan Menerima Edukasi" }
                        .grid.grid-cols-5.gap-x-4 {
                            (InputWrapper::md()
                                .label_for("education-acceptance-yes")
                                .label("Bersedia Menerima Edukasi")
                                .render(
                                html!{
                                    .flex.gap-x-8.py-3
                                        "_"="on input or init if #education-acceptance-yes is the first <input[name=education_acceptance]:checked/> then add @disabled to #rejection-reason then set #rejection-reason's value to '' else remove @disabled from #rejection-reason"{
                                        (Radio::new().name("education_acceptance").id("education-acceptance-yes")
                                            .value("true")
                                            .label("Bersedia")
                                            .render(true))
                                        (Radio::new().name("education_acceptance").id("education-acceptance-no")
                                            .label("Tidak Bersedia")
                                            .value("false")
                                            .render(false))
                                    }
                                }
                            ))
                            .col-span-3{
                                (InputWrapper::md()
                                    .label_for("rejection-reason")
                                    .label("Alasan Penolakan")
                                    .render(
                                        Input::md().placeholder("Alasan Penolakan").id("rejection-reason").name("rejection_reason")
                                            .disabled(true)
                                            .render(None, None)
                                ))
                            }
                        }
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

                    .flex.gap-x-4 "_"="
                        on input 
                            if #eduction-method-other's checked then 
                                remove @disabled from #other-education-method
                            else
                                add @disabled to #other-education-method
                                set #other-educataion-method's value to ''
                            end
                    "{
                        div{
                            (InputWrapper::md().label_for("education-method-verbal").label("Metode Edukasi").render(
                                html!{
                                    .flex.gap-x-8.py-3{
                                        (Radio::new().id("education-method-verbal").name("education_method").value("verbal").label("Verbal")
                                            .render(true))
                                        (Radio::new().id("education-method-written").name("education_method").value("written").label("Tertulis")
                                            .render(false))
                                        (Radio::new().id("education-method-demo").name("education_method").value("demo").label("Demonstrasi")
                                            .render(false))
                                        (Radio::new().id("education-method-other").name("education_method").value("other").label("Lainnya")
                                            .render(false))
                                    }

                                }
                            ))
                        }
                        .flex-1{
                            (InputWrapper::md().label_for("other-education-method").label("Metode Lainnya").render(
                                Input::md().name("other_education_method").id("other-education-method").placeholder("Metode Lainnya")
                                    .disabled(true)
                                    .render(None, None)
                            ))
                        }
                    }
                }
                .flex.flex-col.gap-y-4 {
                    h2 class="text-lg font-bold"{"Tingkat Pendidikan"}
                    .grid.grid-cols-4.gap-x-4
                    "_"="on input from #recipient-education
                            if #recipient-education's selectedOptions[0].value is 'other' then 
                                remove @disabled from #other-relation-education 
                            else 
                                add @disabled to #other-relation-education
                                set #other-relation-education's value to '' 
                            end "{
                        (InputWrapper::md().label_for("recipient-education").label("Pendidikan Terakhir").render(
                            Select::md().name("recipient_education").id("recipient-education")
                                .render(&EDUCATION_LIST, None)
                        ))
                        (InputWrapper::md().label_for("other-relation-education").label("Pendidikan Lainnya").render(
                            Input::md().name("other_relation_education").id("other-relation-education").placeholder("Pendidikan Lainnya")
                                .disabled(true).render(None , None)
                        ))
                        (InputWrapper::md().label_for("literature-ablity").label("Kemampuan Literatur").render(
                            Select::md().name("literature_ability").id("literature-ablity").render(&LITERATURE_ABILITY, Some("good"))
                        ))
                    }
                }
                .flex.flex-col.gap-y-4{
                    h2 class="text-lg font-bold"{"Kemampuan Bahasa"}
                    .flex.gap-x-4
                        "_"="on input
                                    if #recipient-language-nation's checked then 
                                        remove @disabled from #recipient-language-other-only
                                    else
                                        add @disabled to #recipient-language-other-only
                                        set rice to the <input[name='recipient-language-other']:checked:not(#recipient-language-other-only)/>
                                        if no rice then
                                            set can_rice to the first <input[name='recipient-language-other']:not(#recipient-language-other-only)/>
                                            set can_rice's checked to true
                                        end
                                    end
                                    if #recipient-language-other-only's checked then
                                        add @disabled to #recipient-language-name
                                        set #recipient-language-name's value to ''
                                    else
                                        remove @disabled from #recipient-language-name
                                    end"
                    {
                        (InputWrapper::md().label_for("recipient-language-nation").label("Bahasa Utama").render(
                            html!{
                                .flex.gap-x-8.py-3{
                                    (Checkbox::new().id("recipient-language-nation").name("recipient_language_nation").value("true").label("Bahasa Indonesia").render(true))
                                    (Radio::new().id("recipient-language-other-only").name("recipient_language_other").value("only").label("Hanya Bahasa Indonesia").render(true))
                                    (Radio::new().id("recipient-language-other-foreigen").name("recipient_language_other").value("foreign").label("Bahasa Asing").render(false))
                                    (Radio::new().id("recipient-language-other-traditional").name("recipient_language_other").value("traditional").label("Bahasa Daerah").render(false))
                                }
                            }
                        ))
                        (InputWrapper::md().label_for("recipient-language-name").label("Nama Bahasa").render(
                            Input::md().name("recipient_language_name").id("recipient-language-name").placeholder("Nama Bahasa").disabled(true).render(None , None))
                        )
                        (InputWrapper::md().label_for("need-translator").label("Kebutuhan Lainnya").render(
                            html!{
                                .flex.flex-col{
                                    (Checkbox::new().id("need-translator").name("need_translator").value("true").label("Perlu Penerjemah?").render(false))
                                    (Checkbox::new().id("need-interpreter").name("need_interpreter").value("true").label("Ada Gangguan Pendengaran?").render(false))
                                }
                            }
                        ))
                    }
                }
                .flex.flex-col.gap-y-4
                    "_"="on input if #living-place-other's checked then remove @disabled from #other-living-place else add @disabled to #other-living-place then set #other-living-place's value to '' end"
                {
                    h2 class="text-lg font-bold"{"Tempat Tinggal"}
                    .flex.gap-x-4{
                        (InputWrapper::md().label_for("living-place-home").label("Tempat Tinggal").render(
                            html!{
                                div class="flex gap-x-8 py-3"{
                                    (Radio::new().id("living-place-home").name("living_place").value("home").label("Sendiri").render(true))
                                    (Radio::new().id("living-place-parent").name("living_place").value("parent").label("Orang Tua").render(false))
                                    (Radio::new().id("living-place-childern").name("living_place").value("childern").label("Anak").render(false))
                                    (Radio::new().id("living-place-spouse").name("living_place").value("spouse").label("Suami/Istri").render(false))
                                    (Radio::new().id("living-place-other").name("living_place").value("other").label("Lainnya").render(false))
                                }
                            }
                        ))
                        (InputWrapper::md().label_for("other-living-place").label("Tempat Tinggal Lain").render(
                            Input::md().name("other_living_place").id("other-living-place").placeholder("Tempat Tinggal Lainnya")
                                .disabled(true).render(None , None)
                        ))
                    }
                }
                .flex.flex-col.gap-y-4
                    "_"="on input if #religion-other's checked then remove @disabled from #other-religion else add @disabled to #other-religion then set #other-religion's value to '' end"
                {
                    h2 class="text-lg font-bold"{"Agama dan Nilai Kepercayaan"}
                    .flex.gap-x-4{
                        (InputWrapper::md().label_for("religion-islam").label("Agama").render(
                            html!{
                                div class="flex gap-x-8 py-3"{
                                    (Radio::new().id("religion-islam").name("religion").value("islam").label("Islam").render(true))
                                    (Radio::new().id("religion-christian").name("religion").value("christian").label("Kristen").render(false))
                                    (Radio::new().id("religion-protestant").name("religion").value("protestant").label("Protestan").render(false))
                                    (Radio::new().id("religion-hindu").name("religion").value("hindu").label("Hindu").render(false))
                                    (Radio::new().id("religion-budha").name("religion").value("budha").label("Budha").render(false))
                                    (Radio::new().id("religion-konghuchu").name("religion").value("konghuchu").label("Konghuchu").render(false))
                                    (Radio::new().id("religion-other").name("religion").value("other").label("Lainnya").render(false))
                                }
                            }
                        ))
                        (InputWrapper::md().label_for("other-religion").label("Agama Lain").render(
                            Input::md().name("other_religion").id("other-religion").placeholder("Tempat Tinggal Lainnya").disabled(true).render(None , None)
                        ))
                    }
                    (InputWrapper::md().label_for("religion-value").label("Nilai kepercayaan yang dianut").render(
                        Input::md().name("religion_value").id("religion-value").placeholder("Nilai kepercayaan yang dianut").render(None , None)
                    ))
                }
                .flex.flex-col.gap-y-4 {
                    h2 class="text-lg font-bold"{"Hambatan dan Kebutuhan Edukasi"}
                    (InputWrapper::md().label_for("difficulty-0").label("Hambatan").render(
                        html!{
                            .grid.grid-cols-4.gap-x-4.gap-y-2.py-3 {
                                @for (index,item) in DIFFICULTY_LIST.iter().enumerate(){
                                    (Checkbox::new().name("difficulty").id(&format!("difficulty-{index}",)).value(item).label(item).render(false))
                                }
                            }
                        }
                    ))

                    (InputWrapper::md().label_for("requirement-0").label("Kebutuhan").render(
                        html!{
                            .grid.grid-cols-4.gap-x-4.gap-y-2.py-3 {
                                @for (index,item) in REQIUREMENT_LIST.iter().enumerate(){
                                    (Checkbox::new().name("requirement").id(&format!("requirement-{index}",)).value(item).label(item).render(false))
                                }
                            }
                        }
                    ))
                }
            }
            (Button::md().button_type("submit").render("Simpan", Some(maud::PreEscaped(SAVE_ICON))))
        }
    };

    super::create_initial_study_layout(
        template,
        user,
        mc,
        "Isi Kajian Awal Edukasi | GCare",
        body,
        (),
    )
}
