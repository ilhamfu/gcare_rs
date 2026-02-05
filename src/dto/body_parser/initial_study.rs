use std::collections::BTreeMap;

use chrono::Local;

use crate::{
    dto::{
        enums::{
            EducationMethod, EducationRecipientEducation, EducationRecipientLanguage,
            EducationRecipientLivingPlace, EducationRecipientRelation, EducationRecipientReligion,
        },
        InitialStudyCreateInput, SessionErrorsPayload,
    },
    server::{util::session::StateWithSession, RouteResult},
};

use super::BodyParser;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct InitialStudyBody {
    #[serde(default)]
    pub educator_id: Option<i32>,
    pub taken_at_date: chrono::NaiveDate,
    pub taken_at_time: chrono::NaiveTime,
    #[serde(default)]
    pub recipient_patient: bool,
    pub recipient_relation: String,
    pub recipient_other_relation: Option<String>,
    #[serde(default)]
    pub recipient_name: Option<String>,
    pub education_acceptance: bool,
    #[serde(default)]
    pub rejection_reason: Option<String>,
    pub education_method: String,
    #[serde(default)]
    pub other_education_method: Option<String>,
    pub recipient_education: String,
    #[serde(default)]
    pub other_recipient_education: Option<String>,
    pub recipient_language_nation: bool,
    pub recipient_language_other: String,
    #[serde(default)]
    pub recipient_language_name: Option<String>,
    pub living_place: String,
    pub other_living_place: Option<String>,
    pub religion: String,
    pub other_religion: Option<String>,
    pub religion_value: String,
    pub literature_ability: String,
    #[serde(default)]
    pub need_translator: bool,
    #[serde(default)]
    pub need_interpreter: bool,
    #[serde(default)]
    pub difficulty: Vec<String>,
    #[serde(default)]
    pub requirement: Vec<String>,
}

impl InitialStudyBody {
    async fn _parse(self, state: &StateWithSession) -> RouteResult<InitialStudyCreateInput> {
        let mut initial_study_input = InitialStudyCreateInput::default();
        let mut errors = BTreeMap::new();

        initial_study_input.taken_at = self
            .taken_at_date
            .and_time(self.taken_at_time)
            .and_local_timezone(Local)
            .unwrap();

        initial_study_input.educator_id = match (
            state.is_roles_or(crate::server::util::session::UserRole::Employee),
            self.educator_id,
        ) {
            (Ok(_), _) => state.employee_id(),
            _ => unreachable!(),
        };

        if let Ok(value) = match self.recipient_relation.as_str() {
            "patient_only" => Ok(EducationRecipientRelation::Only),
            "parent" => Ok(EducationRecipientRelation::Parent),
            "child" => Ok(EducationRecipientRelation::Child),
            "spouse" => Ok(EducationRecipientRelation::Spouse),
            "other" => Ok(EducationRecipientRelation::Other),
            _ => Err(()),
        } {
            initial_study_input.recipient_relation = value;
        } else {
            errors.insert(
                "recipient_relation".to_owned(),
                "Penerima edukasi tidak sesuai".to_owned(),
            );
        }

        match (
            self.recipient_patient,
            self.recipient_relation.as_str(),
            self.recipient_other_relation.as_deref().map(|st| st.trim()),
            self.recipient_name.as_deref().map(|st| st.trim()),
        ) {
            (true, "patient_only", _, _) => {
                initial_study_input.recipient_patient = true;
                initial_study_input.recipient_relation = EducationRecipientRelation::Only;
                initial_study_input.recipient_other_relation = None;
                initial_study_input.recipient_name = None;
            }
            (patient, "parent", _, Some(name)) if !(name.is_empty()) => {
                initial_study_input.recipient_patient = patient;
                initial_study_input.recipient_relation = EducationRecipientRelation::Parent;
                initial_study_input.recipient_other_relation = None;
                initial_study_input.recipient_name = Some(name.to_owned());
            }
            (patient, "child", _, Some(name)) if !(name.is_empty()) => {
                initial_study_input.recipient_patient = patient;
                initial_study_input.recipient_relation = EducationRecipientRelation::Child;
                initial_study_input.recipient_other_relation = None;
                initial_study_input.recipient_name = Some(name.to_owned());
            }
            (patient, "spouse", _, Some(name)) if !(name.is_empty()) => {
                initial_study_input.recipient_patient = patient;
                initial_study_input.recipient_relation = EducationRecipientRelation::Spouse;
                initial_study_input.recipient_other_relation = None;
                initial_study_input.recipient_name = Some(name.to_owned());
            }
            (patient, "other", Some(other), Some(name))
                if !(other.is_empty() || name.is_empty()) =>
            {
                initial_study_input.recipient_patient = patient;
                initial_study_input.recipient_relation = EducationRecipientRelation::Only;
                initial_study_input.recipient_other_relation = Some(other.to_owned());
                initial_study_input.recipient_name = Some(other.to_owned());
            }
            (false, "patient_only", _, _) => {
                errors.insert(
                    "recipient-patient-error".to_owned(),
                    "Penerima edukasi tidak valid".to_owned(),
                );
            }
            (_, "parent" | "child" | "spouse" | "other", _, ref val)
                if val.as_ref().is_none_or(|st| st.is_empty()) =>
            {
                errors.insert(
                    "recipient-name-error".to_owned(),
                    "Nama penerima edukasi harus di isi".to_owned(),
                );
            }
            (_, "parent" | "child" | "spouse" | "other", ref val, _)
                if val.as_ref().is_none_or(|st| st.is_empty()) =>
            {
                errors.insert(
                    "recipient-other-relation-error".to_owned(),
                    "Penerima edukasi harus di isi".to_owned(),
                );
            }
            _ => {
                unreachable!()
            }
        }

        match (
            self.education_acceptance,
            self.rejection_reason.as_deref().map(|val| val.trim()),
        ) {
            (true, _) => {
                initial_study_input.education_acceptance = true;
                initial_study_input.rejection_reason = None;
            }
            (false, Some(val)) if !val.is_empty() => {
                initial_study_input.education_acceptance = false;
                initial_study_input.rejection_reason = Some(val.to_owned());
            }
            _ => {
                errors.insert(
                    "rejection_reason".to_owned(),
                    "Alasan penolakan edukasi harus diisi".to_owned(),
                );
            }
        }

        match (
            self.education_method.as_str(),
            self.other_education_method.as_deref().map(|val| val.trim()),
        ) {
            ("verbal", _) => {
                initial_study_input.education_method = EducationMethod::Verbal;
                initial_study_input.other_education_method = None;
            }
            ("written", _) => {
                initial_study_input.education_method = EducationMethod::Verbal;
                initial_study_input.other_education_method = None;
            }
            ("demo", _) => {
                initial_study_input.education_method = EducationMethod::Verbal;
                initial_study_input.other_education_method = None;
            }
            ("other", Some(val)) if !val.is_empty() => {
                initial_study_input.education_method = EducationMethod::Other;
                initial_study_input.other_education_method = Some(val.to_owned());
            }
            _ => {
                errors.insert(
                    "other_education_method".to_owned(),
                    "Metode edukasi tidak boleh kosong".to_owned(),
                );
            }
        }

        match (
            self.recipient_education.as_str(),
            self.other_education_method.as_deref().map(|val| val.trim()),
        ) {
            ("elementary", _) => {
                initial_study_input.recipient_education = EducationRecipientEducation::Elementary;
                initial_study_input.other_recipient_education = None;
            }
            ("junior_high", _) => {
                initial_study_input.recipient_education = EducationRecipientEducation::JuniorHigh;
                initial_study_input.other_recipient_education = None;
            }
            ("senior_high", _) => {
                initial_study_input.recipient_education = EducationRecipientEducation::SeniorHigh;
                initial_study_input.other_recipient_education = None;
            }
            ("diploma", _) => {
                initial_study_input.recipient_education = EducationRecipientEducation::Diploma;
                initial_study_input.other_recipient_education = None;
            }
            ("bachelor", _) => {
                initial_study_input.recipient_education = EducationRecipientEducation::Bachelor;
                initial_study_input.other_recipient_education = None;
            }
            ("master", _) => {
                initial_study_input.recipient_education = EducationRecipientEducation::Master;
                initial_study_input.other_recipient_education = None;
            }
            ("other", Some(val)) if !val.is_empty() => {
                initial_study_input.recipient_education = EducationRecipientEducation::Other;
                initial_study_input.other_recipient_education = Some(val.to_owned());
            }
            _ => {
                errors.insert(
                    "other_recipient_education".to_owned(),
                    "Edukasi penerima harus diisi".to_owned(),
                );
            }
        };

        match (
            self.recipient_language_nation,
            self.recipient_language_other.as_str(),
            self.recipient_language_name.as_deref().map(|st| st.trim()),
        ) {
            (true, "only", _) => {
                initial_study_input.recipient_language_nation = true;
                initial_study_input.recipient_language_other = EducationRecipientLanguage::Only;
                initial_study_input.recipient_language_name = None;
            }
            (nation, "traditional", Some(lang_name)) if !lang_name.is_empty() => {
                initial_study_input.recipient_language_nation = nation;
                initial_study_input.recipient_language_other =
                    EducationRecipientLanguage::Traditional;
                initial_study_input.recipient_language_name = Some(lang_name.to_owned());
            }
            (nation, "foreign", Some(lang_name)) if !lang_name.is_empty() => {
                initial_study_input.recipient_language_nation = nation;
                initial_study_input.recipient_language_other = EducationRecipientLanguage::Foreign;
                initial_study_input.recipient_language_name = Some(lang_name.to_owned());
            }
            (false, "only", _) => {
                errors.insert(
                    "recipient-language-nation".to_owned(),
                    "Bahasa penerima edukasi tidak sesuai".to_owned(),
                );
            }
            (_, "foreing" | "traditional", _) => {
                errors.insert(
                    "recipient-language-name".to_owned(),
                    "Nama bahasa harus diisi".to_owned(),
                );
            }
            _ => {
                errors.insert(
                    "recipient-language-nation".to_owned(),
                    "Bahasa penerima edukasi tidak sesuai".to_owned(),
                );
            }
        }

        match (
            self.living_place.as_str(),
            self.other_living_place.as_deref().map(|sr| sr.trim()),
        ) {
            ("home", _) => {
                initial_study_input.living_place = EducationRecipientLivingPlace::Home;
                initial_study_input.other_living_place = None;
            }
            ("parent", _) => {
                initial_study_input.living_place = EducationRecipientLivingPlace::Parent;
                initial_study_input.other_living_place = None;
            }
            ("spouse", _) => {
                initial_study_input.living_place = EducationRecipientLivingPlace::Spouse;
                initial_study_input.other_living_place = None;
            }
            ("offspring", _) => {
                initial_study_input.living_place = EducationRecipientLivingPlace::Offspring;
                initial_study_input.other_living_place = None;
            }
            ("other", Some(sr)) if !sr.is_empty() => {
                initial_study_input.living_place = EducationRecipientLivingPlace::Other;
                initial_study_input.other_living_place = Some(sr.to_owned());
            }
            ("other", _) => {
                errors.insert(
                    "other-living-place".to_owned(),
                    "Tempat Tinggal harus diisi".to_owned(),
                );
            }
            _ => unreachable!(),
        }

        match (
            self.religion.as_str(),
            self.other_religion.as_deref().map(|sr| sr.trim()),
        ) {
            ("islam", _) => {
                initial_study_input.religion = EducationRecipientReligion::Islam;
                initial_study_input.other_religion = None;
            }
            ("catholic", _) => {
                initial_study_input.religion = EducationRecipientReligion::Catholic;
                initial_study_input.other_religion = None;
            }
            ("christian", _) => {
                initial_study_input.religion = EducationRecipientReligion::Christian;
                initial_study_input.other_religion = None;
            }
            ("hindu", _) => {
                initial_study_input.religion = EducationRecipientReligion::Hindu;
                initial_study_input.other_religion = None;
            }
            ("budha", _) => {
                initial_study_input.religion = EducationRecipientReligion::Budha;
                initial_study_input.other_religion = None;
            }
            ("konghuchu", _) => {
                initial_study_input.religion = EducationRecipientReligion::Konghuchu;
                initial_study_input.other_religion = None;
            }
            ("other", Some(st)) if !st.is_empty() => {
                initial_study_input.religion = EducationRecipientReligion::Other;
                initial_study_input.other_religion = Some(st.to_owned());
            }
            ("other", _) => {
                errors.insert("other-religion".to_owned(), "Agama harus diisi".to_owned());
            }
            _ => unreachable!(),
        };
        initial_study_input.literature_ability = self.literature_ability;
        initial_study_input.need_translator = self.need_translator;
        initial_study_input.need_interpreter = self.need_interpreter;
        initial_study_input.difficulty = self.difficulty;
        initial_study_input.requirement = self.requirement;

        if errors.is_empty() {
            Ok(initial_study_input)
        } else {
            Err(SessionErrorsPayload(errors).into())
        }
    }
}

#[async_trait::async_trait]
impl BodyParser for InitialStudyBody {
    type Target = InitialStudyCreateInput;
    async fn parse(self, state: &StateWithSession) -> RouteResult<Self::Target> {
        self._parse(state).await
    }
}
