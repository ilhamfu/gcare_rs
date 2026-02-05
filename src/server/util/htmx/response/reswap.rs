use std::convert::Infallible;

use axum::{
    http::{HeaderName, HeaderValue},
    response::IntoResponseParts,
};

use axum_extra::headers::{Header, HeaderMapExt};

pub static HEADER_NAME: HeaderName = HeaderName::from_static("hx-reswap");

pub struct HxReswap<'a> {
    swap: &'a str,
}

impl<'a> HxReswap<'a> {
    pub fn new(attr: &'a str) -> Self {
        Self { swap: attr }
    }
}

impl<'a> Header for HxReswap<'a> {
    fn encode<E: Extend<axum::http::HeaderValue>>(&self, values: &mut E) {
        values.extend(std::iter::once(HeaderValue::from_str(self.swap).unwrap()))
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

impl<'a> IntoResponseParts for HxReswap<'a> {
    type Error = Infallible;
    fn into_response_parts(
        self,
        mut res: axum::response::ResponseParts,
    ) -> Result<axum::response::ResponseParts, Self::Error> {
        res.headers_mut().typed_insert(self);
        Ok(res)
    }
}
