use axum::{http::StatusCode, response::Redirect};

use crate::dto::SessionErrorsPayload;

#[derive(Debug)]
pub enum Error {
    Axum(axum::Error),
    Sqlx(sqlx::Error),
    Io(std::io::Error),
    Other(String),
    Redirect(Redirect),
    NotFound(String),
    BadRequest(String),
    InvalidBody(SessionErrorsPayload),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Axum(err) => write!(f, "{}", err),
            Error::Sqlx(err) => write!(f, "{}", err),
            Error::Io(err) => write!(f, "{}", err),
            Error::Other(message) => write!(f, "{}", message),
            Error::Redirect(_) => write!(f, "Redirecting"),
            Error::NotFound(to) => write!(f, "Not Found Response with message {}", to),
            Error::BadRequest(to) => write!(f, "Bad Request Response With Message {}", to),
            Error::InvalidBody(_) => write!(f, "Invalid Body"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Sqlx(e) => Some(e),
            Error::Axum(e) => Some(e),
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl axum::response::IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        use Error::*;
        tracing::error!("{:?}", self);
        match self {
            Axum(_) | Sqlx(_) | Io(_) | Other(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "").into_response()
            }
            Redirect(to) => to.into_response(),
            NotFound(to) => (StatusCode::NOT_FOUND, to).into_response(),
            BadRequest(to) => (StatusCode::BAD_REQUEST, to).into_response(),
            InvalidBody(to) => to.into_response(),
        }
    }
}

impl From<sqlx::Error> for Error {
    fn from(value: sqlx::Error) -> Self {
        Self::Sqlx(value)
    }
}

impl From<axum::Error> for Error {
    fn from(value: axum::Error) -> Self {
        Self::Axum(value)
    }
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<SessionErrorsPayload> for Error {
    fn from(value: SessionErrorsPayload) -> Self {
        Self::InvalidBody(value)
    }
}

impl From<axum::response::Redirect> for Error {
    fn from(value: axum::response::Redirect) -> Self {
        Self::Redirect(value)
    }
}
impl Error {
    pub fn not_found(msg: &str) -> Self {
        Self::NotFound(msg.to_owned())
    }
    pub fn bad_request(msg: &str) -> Self {
        Self::BadRequest(msg.to_owned())
    }
    pub fn other(msg: &str) -> Self {
        Self::Other(msg.to_owned())
    }
}
