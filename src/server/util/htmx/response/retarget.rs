use axum::http::{HeaderName, HeaderValue};
use axum_extra::headers::Header;

pub static HEADER_NAME: HeaderName = HeaderName::from_static("hx-reswap");

pub struct HxRetarget<'a> {
    swap: &'a str,
}

impl<'a> HxRetarget<'a> {
    pub fn new(attr: &'a str) -> Self {
        Self { swap: attr }
    }
}

impl<'a> Header for HxRetarget<'a> {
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
