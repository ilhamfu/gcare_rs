use base64::prelude::*;
use core::panic;
use std::{convert::Infallible, fmt::Debug, str::FromStr};

use tracing::error;

pub struct GcareConfig {
    pub main_database_uri: String,
    pub khanza_database_uri: String,
    pub socket: (String, u16),
    pub key: GCareKey,
}

impl Debug for GcareConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GcareConfig")
            .field("key", &"<secret>")
            .field("main_database_uri", &self.main_database_uri)
            .field("khanza_database_uri", &self.khanza_database_uri)
            .finish()
    }
}

impl GcareConfig {
    pub fn init() -> Self {
        if let Err(error) = dotenvy::dotenv() {
            error!(err=%error,"error when loading .env file : ");
            panic!()
        }
        Self::_init().unwrap()
    }

    fn _init() -> Result<Self, Box<dyn std::error::Error>> {
        let host = std::env::var("GCARE_HOST")
            .inspect_err(|_| error!("`GCARE_HOST` is not exists in your system environment"))?;
        let port = std::env::var("GCARE_PORT")
            .inspect_err(|_| error!("`GCARE_PORT` is not exists in your system environment"))?
            .parse()
            .inspect_err(|_| error!("`GCARE_PORT` is not not a number"))?;

        Ok(Self {
            socket:(host,port),
            key: std::env::var("GCARE_KEY")
                .inspect_err(|_| error!("`GCARE_KEY` is not exists in your system environment"))?
                .parse()
                .inspect_err(|_| error!("error when parsing `GCARE_KEY` key, please generate the key with `gcare key` command, and add it to your environment"))?,
            main_database_uri: std::env::var("GCARE_MAIN_DATABASE_URI").inspect_err(|_| {
                error!("`GCARE_MAIN_DATABASE_URI` is not exists in your system environment")
            })?,
            khanza_database_uri: std::env::var("GCARE_KHANZA_URI").inspect_err(|_| {
                error!("`GCARE_KHANZA_URI` is not exists in your system environmen")
            })?,
        })
    }
}

pub struct GCareKey([u8; 64]);

impl AsRef<[u8; 64]> for GCareKey {
    fn as_ref(&self) -> &[u8; 64] {
        &self.0
    }
}

impl FromStr for GCareKey {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.strip_prefix("base64:") {
            Some(key) => {
                let mut val = [0u8; 64];
                BASE64_STANDARD
                    .decode_slice(key, &mut val)
                    .inspect_err(|err| error!(err=%err,"error when parsing `GCARE_KEY` : "))
                    .unwrap();
                Ok(Self([0u8; 64]))
            }
            None => {
                error!("error when parsing `GCARE_KEY` : invalid key type");
                panic!()
            }
        }
    }
}

impl From<&GCareKey> for tower_cookies::Key {
    fn from(val: &GCareKey) -> Self {
        tower_cookies::Key::from(&val.0)
    }
}
