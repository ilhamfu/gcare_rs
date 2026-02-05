use axum::{
    extract::FromRequestParts,
    http::{request::Parts, HeaderMap, StatusCode, Uri},
};
use tracing::debug;

use crate::server::{state::AppRepo, RouteResult};

pub struct HtmxRequest {
    pub boosted: bool,
    pub current_url: Uri,
    pub hrr: bool,
    pub prompt: Option<String>,
    pub target: Option<String>,
    pub trigger_name: Option<String>,
    pub trigger: Option<String>,
}

impl HtmxRequest {
    pub fn not_boosted_or_not_found(&self, message: &str) -> RouteResult<()> {
        if self.boosted {
            Err(crate::server::errors::Error::not_found(message))
        } else {
            Ok(())
        }
    }
}

#[async_trait::async_trait]
impl FromRequestParts<AppRepo> for HtmxRequest {
    type Rejection = (StatusCode, String);
    async fn from_request_parts(
        parts: &mut Parts,
        _state: &AppRepo,
    ) -> Result<Self, Self::Rejection> {
        let header_map = parts.headers.to_owned();

        if !get_header(&header_map, "hx-request")?.is_some_and(|item| item == "true") {
            return Err((StatusCode::BAD_REQUEST, "Error".to_owned()));
        }

        Ok(Self {
            boosted: get_header(&header_map, "hx-boosted")?.is_some_and(|item| item == "true"),
            current_url: get_header(&header_map, "hx-current-url")?
                .and_then(|item| item.parse().ok())
                .unwrap(),
            hrr: false,
            prompt: get_header(&header_map, "hx-prompt")?.map(ToOwned::to_owned),
            target: get_header(&header_map, "hx-target")?.map(ToOwned::to_owned),
            trigger_name: get_header(&header_map, "hx-trigger-name")?.map(ToOwned::to_owned),
            trigger: get_header(&header_map, "hx-trigger")?.map(ToOwned::to_owned),
        })
    }
}
pub fn get_header<'a, 'b>(
    header_map: &'a HeaderMap,
    header: &'a str,
) -> Result<Option<&'b str>, (StatusCode, String)>
where
    'a: 'b,
{
    header_map
        .get(header)
        .map(|item| item.to_str())
        .transpose()
        .map_err(|err| {
            debug!(error=%err,"error when parsing `{header}` header value");
            (StatusCode::BAD_REQUEST, "Error".to_owned())
        })
}
