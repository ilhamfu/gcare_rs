use std::collections::BTreeMap;

use crate::{
    dto::{
        enums::{EducationMedia, EducationMethod, EducationRecipientRelation},
        EducationCreateInput, SessionErrorsPayload,
    },
    server::{
        util::{deserialize_datetime, session::StateWithSession},
        RouteResult,
    },
};

use super::super::BodyParser;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct EducationCreateBody {
    #[serde(deserialize_with = "deserialize_datetime")]
    pub taken_at: chrono::DateTime<chrono::Local>,
    #[serde(default)]
    pub educator_id: Option<i32>,

    pub recipient_patient: bool,
    pub recipient_relation: String,
    #[serde(default)]
    pub recipient_other_relation: Option<String>,
    #[serde(default)]
    pub recipient_name: Option<String>,

    pub method: String,
    #[serde(default)]
    pub other_method: Option<String>,

    pub media: String,
    #[serde(default)]
    pub other_media: Option<String>,
    #[serde(default)]
    pub media_code: Option<String>,

    pub topic: String,
    pub description: String,

    #[serde(default)]
    pub difficulty: Vec<String>,
    #[serde(default)]
    pub requirement: Vec<String>,
}

impl EducationCreateBody {
    async fn _parse(self, state: &StateWithSession) -> RouteResult<EducationCreateInput> {
        let mut input = EducationCreateInput::default();
        let mut errors = BTreeMap::new();

        input.taken_at = self.taken_at;
        input.topic = self.topic.trim().to_owned();
        input.description = self.topic.trim().to_owned();
        input.requirement = self.requirement;
        input.difficulty = self.difficulty;
        input.description = self.description;

        input.educator_id = match (
            state.is_roles_or(crate::server::util::session::UserRole::Employee),
            self.educator_id,
        ) {
            (Ok(_), _) => state.employee_id(),
            _ => unreachable!(),
        };

        match (
            self.recipient_patient,
            self.recipient_relation.as_str(),
            self.recipient_other_relation.as_deref().map(|sr| sr.trim()),
            self.recipient_name.as_deref().map(|sr| sr.trim()),
        ) {
            (true, "patient_only", _, _) => {
                input.recipient_patient = true;
                input.recipient_relation = EducationRecipientRelation::Only;
                input.recipient_other_relation = None;
                input.recipient_name = None;
            }
            (patient, "parent", _, Some(name)) if !(name.is_empty()) => {
                input.recipient_patient = patient;
                input.recipient_relation = EducationRecipientRelation::Parent;
                input.recipient_other_relation = None;
                input.recipient_name = Some(name.to_owned());
            }
            (patient, "child", _, Some(name)) if !(name.is_empty()) => {
                input.recipient_patient = patient;
                input.recipient_relation = EducationRecipientRelation::Child;
                input.recipient_other_relation = None;
                input.recipient_name = Some(name.to_owned());
            }
            (patient, "spouse", _, Some(name)) if !(name.is_empty()) => {
                input.recipient_patient = patient;
                input.recipient_relation = EducationRecipientRelation::Spouse;
                input.recipient_other_relation = None;
                input.recipient_name = Some(name.to_owned());
            }
            (patient, "other", Some(other), Some(name))
                if !(other.is_empty() || name.is_empty()) =>
            {
                input.recipient_patient = patient;
                input.recipient_relation = EducationRecipientRelation::Only;
                input.recipient_other_relation = Some(other.to_owned());
                input.recipient_name = Some(other.to_owned());
            }
            (false, "patient_only", _, _) => {
                errors.insert(
                    "recipient-patient-error".to_owned(),
                    "Penerima edukasi tidak valid".to_owned(),
                );
            }
            (_, "parent" | "child" | "spouse" | "other", _, val)
                if val.as_ref().is_none_or(|st| st.is_empty()) =>
            {
                errors.insert(
                    "recipient-name-error".to_owned(),
                    "Nama penerima edukasi harus di isi".to_owned(),
                );
            }
            (_, "parent" | "child" | "spouse" | "other", val, _)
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
            self.method.as_str(),
            self.other_method.as_deref().map(|val| val.trim()),
        ) {
            ("verbal", _) => {
                input.method = EducationMethod::Verbal;
                input.other_method = None;
            }
            ("written", _) => {
                input.method = EducationMethod::Verbal;
                input.other_method = None;
            }
            ("demo", _) => {
                input.method = EducationMethod::Verbal;
                input.other_method = None;
            }
            ("other", Some(val)) if !val.is_empty() => {
                input.method = EducationMethod::Other;
                input.other_method = Some(val.to_owned());
            }
            _ => {
                errors.insert(
                    "other_education_method".to_owned(),
                    "Metode edukasi tidak boleh kosong".to_owned(),
                );
            }
        }

        match (
            self.media.as_str(),
            self.other_method.as_deref().map(|item| item.trim()),
            self.media_code.as_deref().map(|item| item.trim()),
        ) {
            ("none", _, _) => {
                input.media = EducationMedia::None;
                input.other_media = None;
                input.media_code = None;
            }
            ("leaflet", _, Some(sr)) if !sr.is_empty() => {
                input.media = EducationMedia::Leaflet;
                input.other_media = None;
                input.media_code = Some(sr.to_owned());
            }

            ("audio_visual", _, Some(sr)) if !sr.is_empty() => {
                input.media = EducationMedia::AudioVisual;
                input.other_media = None;
                input.media_code = Some(sr.to_owned());
            }

            ("flip_sheet", _, Some(sr)) if !sr.is_empty() => {
                input.media = EducationMedia::FlipSheet;
                input.other_media = None;
                input.media_code = Some(sr.to_owned());
            }

            ("other", Some(oth), Some(sr)) if !(sr.is_empty() || oth.is_empty()) => {
                input.media = EducationMedia::Other;
                input.other_media = Some(oth.to_owned());
                input.media_code = Some(sr.to_owned());
            }
            ("leaflet" | "audio_visual" | "flip_sheet" | "other", _, sr)
                if sr.is_none_or(|s| s.is_empty()) =>
            {
                errors.insert(
                    "media-code-error".to_owned(),
                    "Kode media tidak boleh kosong".to_owned(),
                );
            }
            ("other", oth, _) if oth.is_none_or(|o| o.is_empty()) => {
                errors.insert(
                    "other-media-error".to_owned(),
                    "Jenis media tidak boleh kosong".to_owned(),
                );
            }
            _ => unreachable!(),
        }

        if errors.is_empty() {
            Ok(input)
        } else {
            Err(SessionErrorsPayload(errors).into())
        }
    }
}

#[async_trait::async_trait]
impl BodyParser for EducationCreateBody {
    type Target = EducationCreateInput;
    async fn parse(self, state: &StateWithSession) -> RouteResult<Self::Target> {
        self._parse(state).await
    }
}
