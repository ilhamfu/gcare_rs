use std::collections::HashMap;

mod base;
mod clear_payload;
mod create;
mod update_expiration_time;

pub use base::*;
pub use clear_payload::*;
pub use create::*;
pub use update_expiration_time::*;

use chrono::{DateTime, Local, NaiveDate};

use super::{PersonSex, PgAsFilter};

pub(super) mod tables {
    pub const TABLE_NAME: &str = "sessions";
    pub const ID: &str = "id";
    pub const USER_ID: &str = "user_id";
    pub const DEVICE_ID: &str = "device_id";
    pub const EXPIRED_AT: &str = "expired_at";
    pub const ISSUED_AT: &str = "issued_at";
    pub const INVALIDATED_AT: &str = "invalidated_at";
    pub const PAYLOAD: &str = "payload";
}

pub struct SessionUser {
    pub id: i32,
    pub username: String,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
    pub person: Option<SessionPerson>,
}

impl SessionUser {
    pub fn employee_name_and_department(&self) -> String {
        let Some(ref person) = self.person else {
            unreachable!()
        };
        let Some(ref employee) = person.employee else {
            unreachable!()
        };
        format!("{} - {}", person.name, employee.department_name)
    }
}

pub struct SessionPerson {
    pub id: i32,
    pub identity_number: String,
    pub name: String,
    pub sex: PersonSex,
    pub birthdate: NaiveDate,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,

    pub employee: Option<SessionEmployee>,
    pub patient: Option<SessionPatient>,
}

pub struct SessionEmployee {
    pub code: String,
    pub department_code: String,
    pub department_name: String,
    pub department_id: i32,

    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
}

pub struct SessionPatient {
    pub code: String,
    pub registered_at: Option<DateTime<Local>>,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FlashMessageType {
    Warning,
    Error,
    Info,
    Success,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct FlashMessage {
    #[serde(rename = "type")]
    pub msg_type: FlashMessageType,
    pub message: String,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct SessionPayload {
    pub flash_message: Option<FlashMessageType>,
    pub form: HashMap<String, String>,
    pub error: HashMap<String, String>,
}

pub enum SessionFilter {
    Id(String),
    DeviceId(String),
    Valid,
    NotExpired,
}

impl PgAsFilter for SessionFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {
        match self {
            SessionFilter::Id(id) => {
                qb.push(" and ses.id = ").push_bind(id);
            }
            SessionFilter::Valid => {
                qb.push(" and ses.invalidated_at is null");
            }
            SessionFilter::DeviceId(d_id) => {
                qb.push(" and ses.device_id = ").push_bind(d_id);
            }
            SessionFilter::NotExpired => {
                qb.push(" and ses.expired_at > NOW()");
            }
        }
    }
}
