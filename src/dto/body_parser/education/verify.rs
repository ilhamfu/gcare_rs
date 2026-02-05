use std::collections::BTreeMap;

use crate::{
    dto::{
        body_parser::BodyParser, get_temp_media, validate_unverified_education_by_ids,
        SessionErrorsPayload, TempMedia,
    },
    server::{util::session::StateWithSession, RouteResult},
};

#[derive(Default)]
pub struct TempEducationVerfiyInput {
    pub education_ids: Vec<i32>,
    pub signature_media: TempMedia,
    pub verified_by_id: i32,
}

#[derive(serde::Deserialize)]
pub struct EducationVerifyBody {
    pub education_ids: Vec<i32>,
    pub signature_media_id: i32,
    pub verified_by_id: Option<i32>,
}

impl EducationVerifyBody {
    async fn _parse(self, state: &StateWithSession) -> RouteResult<TempEducationVerfiyInput> {
        let mut input = TempEducationVerfiyInput::default();
        let mut errors = BTreeMap::new();

        if state
            .is_roles_or(crate::server::util::session::UserRole::Employee)
            .is_ok()
        {
            input.verified_by_id = state.employee_id();
        }
        let mut conn = state.pool.acquire().await?;

        input.education_ids =
            validate_unverified_education_by_ids(&mut *conn, &self.education_ids).await?;

        if let Some(media) = get_temp_media(&mut *conn, self.signature_media_id).await? {
            input.signature_media = media;
        } else {
            errors.insert("errors".to_owned(), "errors 2".to_owned());
        }

        if errors.is_empty() {
            Ok(input)
        } else {
            Err(SessionErrorsPayload(errors).into())
        }
    }
}

#[async_trait::async_trait]
impl BodyParser for EducationVerifyBody {
    type Target = TempEducationVerfiyInput;
    async fn parse(self, state: &StateWithSession) -> RouteResult<Self::Target> {
        self._parse(state).await
    }
}
