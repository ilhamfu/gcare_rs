use crate::{
    dto::{body_parser::BodyParser, ValidateEmployeeMappingRequestInput},
    server::{util::session::StateWithSession, RouteResult},
};

#[derive(serde::Deserialize)]
pub struct ValidateEmployeeBody {
    pub token: String,
    pub accept: String,
    #[serde(default)]
    pub reason: Option<String>,
}

impl ValidateEmployeeBody {
    async fn _parse(
        self,
        state: &StateWithSession,
    ) -> RouteResult<ValidateEmployeeMappingRequestInput> {
        let mut conn = state.pool.acquire().await?;
        let mut input: ValidateEmployeeMappingRequestInput = Default::default();

        // if let Some(request) =
        //     get_employee_mapping_request_by_token(&mut conn, &self.token, None).await?
        // {
        //     input.request = request;
        // } else {
        //     return Err(crate::server::errors::Error::not_found(
        //         "Permintaan tidak ditemukan",
        //     ));
        // }
        //
        // match (
        //     self.accept.as_ref(),
        //     self.reason.as_ref().map(|ss| ss.trim()),
        // ) {
        //     ("on", _) => {
        //         input.accept = true;
        //         input.reason = None;
        //     }
        //     ("off", Some(text)) => {
        //         input.accept = false;
        //         input.reason = Some(text.to_owned());
        //     }
        //     _ => {
        //         unimplemented!()
        //     }
        // }

        Ok(input)
    }
}

#[async_trait::async_trait]
impl BodyParser for ValidateEmployeeBody {
    type Target = ValidateEmployeeMappingRequestInput;
    async fn parse(self, state: &StateWithSession) -> RouteResult<Self::Target> {
        self._parse(state).await
    }
}
