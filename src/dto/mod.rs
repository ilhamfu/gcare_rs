use sqlx::Row;

mod auth;
mod department;
mod device;
mod education;
mod education_template;
mod employee;
mod employee_mapping_request;
mod initial_study;
mod media;
mod media_upload_url;
mod medical_checkup;
mod patient;
mod person;
mod session;
mod temp_media;
mod user;

pub mod body_parser;
pub mod enums;

pub use auth::*;
pub use department::*;
pub use device::*;
pub use education::*;
pub use education_template::*;
pub use employee::*;
pub use employee_mapping_request::*;
pub use initial_study::*;
pub use media::*;
pub use media_upload_url::*;
pub use medical_checkup::*;
pub use patient::*;
pub use person::*;
pub use session::*;
pub use temp_media::*;

use sqlx::postgres::PgRow;
pub use user::*;

type UtcDateTime = chrono::DateTime<chrono::Local>;

pub struct Device {
    pub id: String,
}

pub trait PrefixedFromRow: Sized {
    fn column_names(prefix: &str, column_name: &str) -> String {
        let mut res = prefix.to_owned();
        res.push_str(column_name);

        res
    }
    fn from_row_prefix(row: &PgRow, prefix: &str) -> sqlx::Result<Self>;
    fn from_row(row: &PgRow) -> sqlx::Result<Self> {
        Self::from_row_prefix(row, "")
    }
}
pub fn try_get_prefix<'a, I: sqlx::Type<sqlx::Postgres> + sqlx::Decode<'a, sqlx::Postgres>>(
    row: &'a PgRow,
    prefix: &str,

    column_name: &str,
) -> sqlx::Result<I> {
    row.try_get(format!("{prefix}__{column_name}").as_str())
}
