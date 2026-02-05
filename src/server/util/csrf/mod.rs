mod req;
mod res;
pub use req::*;
pub use res::*;

pub static CSRF_TOKEN_COOKIE: &str = "GCARE-CSRF";
