use crate::{
    dto::{InitialStudyDetail, MedicalCheckupWithPatien, UserForSession},
    ui::components::detail_card::DetailCard,
};
use maud::{html, Markup};

use crate::ui::templates::BaseTemplate;

pub struct InitialStudyDisplay {
    time: String,
    employee: String,
    employee_department: String,
    acceptance: String,
    rejection_reason: String,
    recipient: String,
    recipient_name: String,
    education_method: String,
    education: String,
    literature_abilty: String,
    language: String,
    need_translator: String,
    need_interpreter: String,
    difficulty: Vec<String>,
    requirement: Vec<String>,
}

impl From<&InitialStudyDetail> for InitialStudyDisplay {
    fn from(value: &InitialStudyDetail) -> Self {
        Self {
            time: value
                .taken_at
                .format_localized("%A, %d %B %Y | %R", chrono::Locale::id_ID)
                .to_string(),
            employee: value.educator.person.name.to_owned(),
            employee_department: value.educator.department.name.to_owned(),
            acceptance: (if value.education_acceptance {
                "Ya"
            } else {
                "Tidak"
            })
            .to_owned(),
            rejection_reason: value.rejection_reason.as_deref().unwrap_or("-").to_owned(),
            recipient: {
                let mut res = if value.recipient_patient {
                    if matches!(
                        value.recipient_relation,
                        crate::dto::enums::EducationRecipientRelation::Only
                    ) {
                        "Hanya Pasien"
                    } else {
                        "Pasien dan "
                    }
                } else {
                    ""
                }
                .to_owned();
                res.push_str(match value.recipient_relation {
                    crate::dto::enums::EducationRecipientRelation::Only => "",
                    crate::dto::enums::EducationRecipientRelation::Parent => "Orang Tua",
                    crate::dto::enums::EducationRecipientRelation::Child => "Anak",
                    crate::dto::enums::EducationRecipientRelation::Spouse => "Suami/Istri",
                    crate::dto::enums::EducationRecipientRelation::Other => value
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
            recipient_name: value.recipient_name.as_deref().unwrap_or("-").to_owned(),
            education_method: match value.education_method {
                crate::dto::enums::EducationMethod::Verbal => "Verbal",
                crate::dto::enums::EducationMethod::Written => "Tertulis",
                crate::dto::enums::EducationMethod::Demo => "Demonstrasi",
                crate::dto::enums::EducationMethod::Other => {
                    value.other_education_method.as_deref().unwrap_or("-")
                }
            }
            .to_owned(),
            education: match value.recipient_education {
                crate::dto::enums::EducationRecipientEducation::Elementary => "SD Sederajat",
                crate::dto::enums::EducationRecipientEducation::JuniorHigh => "SMP Sederajat",
                crate::dto::enums::EducationRecipientEducation::SeniorHigh => "SMA Sederajat",
                crate::dto::enums::EducationRecipientEducation::Diploma => "Diploma",
                crate::dto::enums::EducationRecipientEducation::Bachelor => "Sarjana",
                crate::dto::enums::EducationRecipientEducation::Master => "Pasca Sarjana",
                crate::dto::enums::EducationRecipientEducation::Other => {
                    value.other_recipient_education.as_deref().unwrap_or("-")
                }
            }
            .to_owned(),
            literature_abilty: value.literature_ability.to_owned(),
            language: {
                let mut item = String::default();
                if value.recipient_language_nation {
                    item.push_str("Bahasa indonesia");
                }

                item.push_str(match value.recipient_language_other {
                    crate::dto::enums::EducationRecipientLanguage::Only => "",
                    crate::dto::enums::EducationRecipientLanguage::Traditional => {
                        "Bahasa Daerah - "
                    }
                    crate::dto::enums::EducationRecipientLanguage::Foreign => "Bahasa Asing - ",
                });

                item.push_str(value.recipient_language_name.as_deref().unwrap_or_default());

                item
            },
            need_translator: if value.need_translator {
                "Perlu Penerjemah"
            } else {
                "Tidak Perlu Penerjemah"
            }
            .to_owned(),
            need_interpreter: if value.need_interpreter {
                "Perlu"
            } else {
                "Tidak Perlu"
            }
            .to_owned(),
            difficulty: value.difficulty.clone(),
            requirement: value.requirement.clone(),
        }
    }
}

pub fn create_initial_study_detail_page(
    template: &BaseTemplate,
    user: &Option<UserForSession>,
    mc: &MedicalCheckupWithPatien,
    data: impl Into<InitialStudyDisplay>,
) -> Markup {
    let data = data.into();
    let body = html! {
        div class="flex flex-col gap-y-4"{
            h2 class="font-bold text-xl"{"Kajian Kebutuhan Edukasi"}
            div class="grid grid-cols-3"{
                (DetailCard::lg().render("Tanggal Dan Jam",&data.time))
                (DetailCard::lg().render("Pengkaji",&data.employee))
                (DetailCard::lg().render("Status Pegawai",&data.employee_department))
            }
            div class="self-stretch h-0.5 bg-gray-200"{}
            h2 class="font-bold text-xl"{"Kesediaan Menerima Edukasi"}
            div class="grid grid-cols-3 gap-y-4"{
                (DetailCard::lg().render("Kesediaan",&data.acceptance))
                div class="col-start-2 col-span-full"{
                    (DetailCard::lg().render("Alasan",&data.rejection_reason))
                }
                (DetailCard::lg().render("Penerima Edukasi",&data.recipient))
                (DetailCard::lg().render("Nama Penerima",&data.recipient_name))
                (DetailCard::lg().render("Metode Edukasi",&data.education_method))
            }
            h2 class="font-bold text-xl mt-4"{"Tingkat Pendidikan"}
            div class="grid grid-cols-3"{
                (DetailCard::lg().render("Tingkat Pendidikan",&data.education))
                (DetailCard::lg().render("Kemampuan Baca Tulis",&data.literature_abilty))
            }
            h2 class="font-bold text-xl mt-4"{"Kemampuan Bahasa"}
            div class="grid grid-cols-3"{
                (DetailCard::lg().render("Bahasa Utama",&data.language))
                (DetailCard::lg().render("Penerjemah",&data.need_translator))
                (DetailCard::lg().render("Gangguan Bahasa Isyarat",&data.need_interpreter))
            }
            h2 class="font-bold text-xl mt-4"{"Hambatan dan Kebutuhan Edukasi"}
            div class="grid grid-cols-3"{
                div class="flex flex-col"{
                    span class="text-base"{"Hambatan"}
                    ul class="text-lg font-semibold" {
                        @for item in data.difficulty {
                            li { (item) }
                        }
                    }
                }
                div class="flex flex-col"{
                    span class="text-base"{"Kebutuhan"}
                    ul class="text-lg font-semibold" {
                        @for item in data.requirement {
                            li { (item) }
                        }
                    }
                }
            }
        }
    };

    super::create_initial_study_layout(template, user, mc, "Kajain Awal | GCare", body, ())
}
