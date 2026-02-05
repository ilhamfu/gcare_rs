use std::collections::BTreeMap;

use crate::{
    dto::{enums::EducationRecipientRelation, EducationCreateManyInput, SessionErrorsPayload},
    server::{
        util::{deserialize_datetime, session::StateWithSession},
        RouteResult,
    },
};

use super::super::BodyParser;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct EducationCreateManyBody {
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

    pub template_ids: Vec<i32>,

    #[serde(default)]
    pub difficulty: Vec<String>,
    #[serde(default)]
    pub requirement: Vec<String>,
}

impl EducationCreateManyBody {
    async fn _parse(self, state: &StateWithSession) -> RouteResult<EducationCreateManyInput> {
        let mut input = EducationCreateManyInput::default();
        let mut errors = BTreeMap::new();

        input.taken_at = self.taken_at;
        input.difficulty = self.difficulty;
        input.requirement = self.requirement;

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
        };

        input.template_ids = self.template_ids;

        if errors.is_empty() {
            Ok(input)
        } else {
            Err(SessionErrorsPayload(errors).into())
        }
    }
}

#[async_trait::async_trait]
impl BodyParser for EducationCreateManyBody {
    type Target = EducationCreateManyInput;
    async fn parse(self, state: &StateWithSession) -> RouteResult<Self::Target> {
        self._parse(state).await
    }
}
