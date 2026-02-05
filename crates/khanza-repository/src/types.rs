use std::str::FromStr;

use lazy_static::lazy_static;
use regex::Regex;
use sqlx::{
    encode::IsNull, error::BoxDynError, mysql::MySqlTypeInfo, prelude::Type, Database, Decode,
    Encode, MySql,
};

lazy_static! {
    static ref ENCODE_REGEX: Regex = Regex::new(r"(\d{4})/(\d{2})/(\d{2})/(\d{6})").unwrap();
    static ref DECODE_REGEX: Regex = Regex::new(r"(\d{4})(\d{2})(\d{2})(\d{6})").unwrap();
}

#[derive(Debug)]
pub struct KhanzaMedicalCheckupCode(String);

impl AsRef<String> for KhanzaMedicalCheckupCode {
    fn as_ref(&self) -> &String {
        &self.0
    }
}

impl<'r, DB: Database> Decode<'r, DB> for KhanzaMedicalCheckupCode
where
    &'r str: Decode<'r, DB>,
{
    fn decode(value: <DB as Database>::ValueRef<'r>) -> Result<Self, BoxDynError> {
        let value = <&str as Decode<DB>>::decode(value)?;
        let rr = ENCODE_REGEX.captures(value).unwrap();
        Ok(Self(format!("{}{}{}{}", &rr[1], &rr[2], &rr[3], &rr[4])))
    }
}

impl Encode<'_, MySql> for KhanzaMedicalCheckupCode {
    fn encode_by_ref(&self, buf: &mut Vec<u8>) -> Result<IsNull, BoxDynError> {
        let rr = DECODE_REGEX.captures(&self.0).unwrap();
        let result = format!("{}/{}/{}/{}", &rr[1], &rr[2], &rr[3], &rr[4]);
        <&str as Encode<MySql>>::encode(&result, buf)
    }
}

impl Type<MySql> for KhanzaMedicalCheckupCode {
    fn type_info() -> MySqlTypeInfo {
        <str as Type<MySql>>::type_info()
    }

    fn compatible(ty: &MySqlTypeInfo) -> bool {
        <str as Type<MySql>>::compatible(ty)
    }
}

impl std::fmt::Display for KhanzaMedicalCheckupCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for KhanzaMedicalCheckupCode {
    type Err = std::io::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if DECODE_REGEX.is_match(s) {
            return Ok(Self(String::from(s)));
        }
        Err(std::io::Error::other("error when decding data"))
    }
}
