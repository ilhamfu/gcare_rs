use std::collections::BTreeMap;

use crate::{
    dto::{
        enums::{EducationMedia, EducationMethod},
        EducationTemplateCreateInput, SessionErrorsPayload,
    },
    server::{util::session::StateWithSession, RouteResult},
};

use super::BodyParser;

#[derive(serde::Deserialize)]
pub struct EducationTemplateCreateBody {
    pub method: String,
    #[serde(default)]
    pub other_method: Option<String>,

    pub media: String,
    #[serde(default)]
    pub other_media: Option<String>,
    #[serde(default)]
    pub media_code: Option<String>,

    pub topic: String,
    pub title: String,
    pub description: String,
}

impl EducationTemplateCreateBody {
    async fn _parse(self, state: &StateWithSession) -> RouteResult<EducationTemplateCreateInput> {
        let mut input = EducationTemplateCreateInput::default();
        let mut errors = BTreeMap::new();

        input.topic = self.topic.trim().to_owned();
        input.title = self.title.trim().to_owned();
        input.description = self.description.trim().to_owned();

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
                    "other-education-method-errors".to_owned(),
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
impl BodyParser for EducationTemplateCreateBody {
    type Target = EducationTemplateCreateInput;
    async fn parse(self, state: &StateWithSession) -> RouteResult<Self::Target> {
        self._parse(state).await
    }
}
