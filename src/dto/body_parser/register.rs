use std::collections::BTreeMap;

use crate::{
    dto::{is_user_with_email_exists, is_user_with_username_exists, RegisterInput},
    server::{util::session::StateWithSession, RouteResult},
    util::hash_password,
};

use super::BodyParser;

#[derive(serde::Deserialize)]
pub struct RegisterBody {
    pub username: String,
    pub email: String,
    pub password: String,
    pub password_confirm: String,
}

impl RegisterBody {
    async fn _parse(self, state: &StateWithSession) -> RouteResult<RegisterInput> {
        let mut input = RegisterInput::default();
        let mut errors = BTreeMap::new();
        let mut conn = state.pool.acquire().await?;

        if self.password_confirm != self.password {
            errors.insert("password-confirm-error", "Konfirmasi password salah");
        } else {
            input.password = hash_password(&self.password)?;
        }

        if !is_user_with_username_exists(&mut conn, self.username.trim()).await? {
            input.username = self.username
        }
        if !is_user_with_email_exists(&mut conn, self.email.trim()).await? {
            input.email = self.email
        }

        Ok(input)
    }
}

#[async_trait::async_trait]
impl BodyParser for RegisterBody {
    type Target = RegisterInput;
    async fn parse(self, state: &StateWithSession) -> RouteResult<Self::Target> {
        self._parse(state).await
    }
}
