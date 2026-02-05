use axum::{
    body::to_bytes,
    extract::{FromRequest, FromRequestParts, Request},
};
use serde::de::DeserializeOwned;
use tower_cookies::Cookies;

use crate::server::{errors::Error, state::AppRepo};

use super::CSRF_TOKEN_COOKIE;

pub struct CsrfForm<Form>(pub Form)
where
    Form: 'static + DeserializeOwned;

#[async_trait::async_trait]
impl<Form> FromRequest<AppRepo> for CsrfForm<Form>
where
    Form: 'static + DeserializeOwned,
{
    type Rejection = Error;
    async fn from_request(req: Request, state: &AppRepo) -> Result<Self, Self::Rejection> {
        #[derive(serde::Deserialize)]
        struct Token {
            #[serde(rename = "_token")]
            token: String,
        }

        let (mut parts, body) = req.into_parts();
        let Ok(cookie_jar): Result<Cookies, _> =
            Cookies::from_request_parts(&mut parts, state).await
        else {
            return Err(Error::other("error when extracting cookies"));
        };

        let key = (&state.config.key).into();
        let private_cookie = cookie_jar.private(&key);

        let cookie_csrf = match private_cookie.get(CSRF_TOKEN_COOKIE) {
            Some(ref oth) => oth.value().to_owned(),
            None => {
                return Err(Error::other("csrf cookie is not found"));
            }
        };

        let (body, token_csrf) = {
            let body = to_bytes(body, usize::MAX).await?;
            let Ok(Token { token }) = serde_html_form::from_bytes(&body) else {
                return Err(Error::other("error when deserializing csrf token"));
            };
            let body: Form = match serde_html_form::from_bytes(&body) {
                Ok(ok) => ok,
                Err(err) => {
                    tracing::error!("{err:?}");
                    return Err(Error::other("error when deserialzing body"));
                }
            };

            (body, token)
        };

        if token_csrf != cookie_csrf {
            return Err(Error::other("invalid csrf token"));
        }

        Ok(Self(body))
    }
}
