use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
};
use cookie::{time::Duration, Cookie};
use tower_cookies::Cookies;

use crate::server::state::AppRepo;

use super::CSRF_TOKEN_COOKIE;

pub static CSRF_MAX_AGE: i64 = 5;

pub struct CsrfToken {
    csrf_token: String,
}

impl CsrfToken {
    pub fn token(&self) -> &str {
        self.csrf_token.as_str()
    }
}

#[async_trait::async_trait]
impl FromRequestParts<AppRepo> for CsrfToken {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(req: &mut Parts, state: &AppRepo) -> Result<Self, Self::Rejection> {
        let cookie = Cookies::from_request_parts(req, state).await?;

        let key = (&state.config.key).into();
        let private_cookie = cookie.private(&key);

        let csrf_cookie = "";
        let cookie = Cookie::build((CSRF_TOKEN_COOKIE, csrf_cookie))
            .path("/")
            .max_age(Duration::minutes(CSRF_MAX_AGE))
            .http_only(true)
            .build();

        private_cookie.add(cookie);

        Ok(Self {
            csrf_token: csrf_cookie.to_owned(),
        })
    }
}
