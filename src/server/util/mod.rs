use chrono::TimeZone;
use serde::Deserialize;

pub mod csrf;
pub mod error_maps;
pub mod file_upload;
pub mod htmx;
pub mod redirect_new_user;
pub mod redirect_or_back;
pub mod session;

pub fn deserialize_datetime<'de, D>(
    deserializer: D,
) -> Result<chrono::DateTime<chrono::Local>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    let naive = chrono::NaiveDateTime::parse_from_str(&s, "%Y-%m-%dT%H:%M")
        .map_err(serde::de::Error::custom)?;
    Ok(chrono::Local
        .from_local_datetime(&naive)
        .earliest()
        .unwrap())
}

pub fn deserialize_opt_if_negative<'de, D>(deserializer: D) -> Result<Option<i32>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = Option::<i32>::deserialize(deserializer)
        .ok()
        .and_then(|item| item);

    Ok(s.and_then(|item| if item > 0 { Some(item) } else { None }))
}
