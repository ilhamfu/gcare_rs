use std::collections::BTreeMap;

use crate::{
    dto::{get_insecure_user_by_credential, InsecureUser, SessionErrorsPayload},
    server::{state::AppRepo, util::session::StateWithSession, RouteResult},
    util::verify_password,
};

use super::BodyParser;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct LoginBody {
    pub credential: String,
    pub password: String,
}

impl LoginBody {
    async fn _parse(self, state: &StateWithSession) -> RouteResult<LoginInput> {
        let mut conn = state.pool.acquire().await?;

        let errors = SessionErrorsPayload(BTreeMap::from([(
            "credential-error".to_owned(),
            "username/email tidak terdaftar atau password salah".to_owned(),
        )]));

        let sanitized_credential = self.credential.trim();

        let Some(user) = get_insecure_user_by_credential(&mut conn, sanitized_credential).await?
        else {
            return Err(errors.into());
        };

        if verify_password(state, &user.hashed_password, self.password.trim()).unwrap() {
            Ok(LoginInput { user })
        } else {
            Err(errors.into())
        }
    }
}

#[async_trait::async_trait]
impl BodyParser for LoginBody {
    type Target = LoginInput;

    async fn parse(self, state: &StateWithSession) -> RouteResult<Self::Target> {
        self._parse(state).await
    }
}
pub struct LoginInput {
    pub user: InsecureUser,
}
