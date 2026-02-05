macro_rules! setter {
    ($ident:ident:$type:ty) => {
        pub fn $ident(mut self, $ident: $type) -> Self {
            self.$ident = $ident;
            self
        }
    };

    ($ident:ident:$type:ty;some) => {
        pub fn $ident(mut self, $ident: $type) -> Self {
            self.$ident = Some($ident);
            self
        }
    };
    ($ident:ident,$name:ident:$val:path) => {
        pub fn $ident(mut self) -> Self {
            self.$name = $val;
            self
        }
    };
    (@default $ident:ident,$name:ident:$val:path) => {
        pub fn $ident() -> Self {
            Self {
                $name: $val,
                ..Default::default()
            }
        }
    };
}

use argon2::{password_hash::SaltString, Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::{http::Uri, response::Redirect};
use axum_extra::routing::TypedPath;
use rand::{distributions::Alphanumeric, rngs::OsRng, Rng};
pub(crate) use setter;

use crate::server::{route::AxumToRoute, state::AppRepo, RouteResult};

pub fn generate_ids(len: u8) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(len as usize)
        .map(char::from)
        .collect()
}

pub trait SqlxResultExtension<T> {
    fn opt_if_not_found(self) -> Result<Option<T>, sqlx::Error>;
}

impl<T> SqlxResultExtension<T> for Result<T, sqlx::Error> {
    fn opt_if_not_found(self) -> Result<Option<T>, sqlx::Error> {
        self.map_or_else(
            |err| {
                if matches!(err, sqlx::Error::RowNotFound) {
                    Ok(None)
                } else {
                    Err(err)
                }
            },
            |item| Ok(Some(item)),
        )
    }
}

pub trait OptionExtension<T> {
    fn some_or_redirect_to<P: TypedPath>(
        self,
        to_route: P,
        previous_url: Option<&Uri>,
    ) -> Result<T, Redirect>;
    fn some_or_not_found(self, message: &str) -> RouteResult<T>;
}

impl<T> OptionExtension<T> for Option<T> {
    fn some_or_redirect_to<P: TypedPath>(
        self,
        to_route: P,
        previous_uri: Option<&Uri>,
    ) -> Result<T, Redirect> {
        match self {
            Some(val) => Ok(val),
            None => Err(Redirect::to_route_with_previous_uri(to_route, previous_uri)),
        }
    }
    fn some_or_not_found(self, message: &str) -> RouteResult<T> {
        self.ok_or(crate::server::errors::Error::not_found(message))
    }
}

pub fn hash_password(candidate: &str) -> RouteResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon = Argon2::default();

    let hashed_password = argon.hash_password(candidate.as_bytes(), &salt).unwrap();

    Ok(hashed_password.to_string())
}

pub fn verify_password(
    _state: &AppRepo,
    _hashed_password: &str,
    _candidate_password: &str,
) -> Result<bool, ()> {
    let parsed_hash = match PasswordHash::new(_hashed_password) {
        Ok(item) => item,
        Err(_) => return Ok(false),
    };
    Ok(Argon2::default()
        .verify_password(_candidate_password.as_bytes(), &parsed_hash)
        .is_ok())
}
