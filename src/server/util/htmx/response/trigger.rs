use std::{collections::BTreeMap, convert::Infallible};

use axum::{
    http::{HeaderName, HeaderValue},
    response::{IntoResponse, IntoResponseParts},
};

use axum_extra::headers::{Header, HeaderMapExt};

pub static HEADER_NAME: HeaderName = HeaderName::from_static("hx-trigger");

pub struct HxTriggerBuilder {
    events: BTreeMap<String, Option<serde_json::Value>>,
}
impl HxTriggerBuilder {
    pub fn add(mut self, event_name: &str, value: Option<serde_json::Value>) -> Self {
        self.events.insert(event_name.to_owned(), value);
        self
    }

    pub fn build(self) -> HxTrigger {
        HxTrigger {
            events: self.events,
        }
    }
    pub fn new() -> Self {
        Self {
            events: BTreeMap::new(),
        }
    }
}

pub struct HxTrigger {
    events: BTreeMap<String, Option<serde_json::Value>>,
}

impl HxTrigger {
    pub fn single(event_name: &str, value: serde_json::Value) -> Self {
        Self {
            events: BTreeMap::from([(event_name.to_owned(), Some(value))]),
        }
    }
    pub fn event_only(event_name: &str) -> Self {
        Self {
            events: BTreeMap::from([(event_name.to_owned(), None)]),
        }
    }

    pub fn builder() -> HxTriggerBuilder {
        HxTriggerBuilder::new()
    }
}

impl Header for HxTrigger {
    fn encode<E: Extend<axum::http::HeaderValue>>(&self, values: &mut E) {
        values.extend(std::iter::once(
            HeaderValue::from_str(&serde_json::to_string(&self.events).unwrap()).unwrap(),
        ))
    }
    fn name() -> &'static axum::http::HeaderName {
        &HEADER_NAME
    }

    fn decode<'i, I>(values: &mut I) -> Result<Self, axum_extra::headers::Error>
    where
        Self: Sized,
        I: Iterator<Item = &'i HeaderValue>,
    {
        todo!()
    }
}

impl IntoResponseParts for HxTrigger {
    type Error = Infallible;
    fn into_response_parts(
        self,
        mut res: axum::response::ResponseParts,
    ) -> Result<axum::response::ResponseParts, Self::Error> {
        res.headers_mut().typed_insert(self);
        Ok(res)
    }
}
