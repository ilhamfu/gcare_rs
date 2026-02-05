use std::convert::Infallible;

use axum::{extract::FromRequestParts, http::request::Parts, response::Redirect, RequestPartsExt};
use axum_extra::routing::TypedPath;
use tower_cookies::Cookies;

use crate::server::{route::AxumToRoute, state::AppRepo};

use super::session::GCARE_REDIRECT_COOKIE;

pub struct RedirectOrBack {
    from: Option<String>,
}

impl RedirectOrBack {
    pub fn redirect_to(&self, route: impl TypedPath) -> Redirect {
        match self.from {
            Some(ref item) => Redirect::to(&item),
            None => Redirect::to_route(route),
        }
    }
}

#[async_trait::async_trait]
impl FromRequestParts<AppRepo> for RedirectOrBack {
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppRepo,
    ) -> Result<Self, Self::Rejection> {
        let key = (&state.config.key).into();
        let cookie = parts.extract::<Cookies>().await.unwrap();
        let keyed_cookie = cookie.private(&key);

        let from = keyed_cookie
            .get(GCARE_REDIRECT_COOKIE)
            .map(|item| item.value().to_string());

        Ok(Self { from })
    }
}
