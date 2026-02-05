use argon2::{password_hash::SaltString, Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use rand::rngs::OsRng;

use crate::server::state::AppRepo;

pub fn hash_password(state: &AppRepo, candidate: &str) -> Result<String, ()> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let hashed_password = argon2.hash_password(candidate.as_bytes(), &salt).unwrap();

    Ok(hashed_password.to_string())
}

pub fn verify_password(
    state: &AppRepo,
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
