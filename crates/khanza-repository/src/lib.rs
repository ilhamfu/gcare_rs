use chrono::{DateTime, Local, NaiveDate};
use handler::{get_employee_by_credential, get_medical_checkup_by_id, get_patient_by_code};

use sqlx::MySqlPool;
use types::KhanzaMedicalCheckupCode;

mod handler;
mod types;

#[derive(Debug)]
pub struct KhanzaRepository {
    pool: MySqlPool,
}

#[derive(Debug)]
pub struct KhanzaPatient {
    pub identity_number: String,
    pub code: String,
    pub name: String,
    pub sex: KhanzaSex,
    pub birthdate: NaiveDate,
}

#[derive(Debug)]
pub struct KhanzaEmployee {
    pub identity_number: String,
    pub code: String,
    pub name: String,
    pub sex: KhanzaSex,
    pub birthdate: NaiveDate,
}
#[derive(Debug)]
pub struct KhanzaMedicalCheckup {
    pub code: KhanzaMedicalCheckupCode,
    pub patient_code: String,
    pub registrated_at: DateTime<Local>,
}

#[derive(Debug, sqlx::Type)]
#[repr(i32)]
pub enum KhanzaSex {
    Male = 1,
    Female = 2,
}

impl KhanzaRepository {
    pub async fn try_init(uri: &str) -> sqlx::Result<Self> {
        Ok(Self {
            pool: sqlx::MySqlPool::connect(uri).await?,
        })
    }
}

impl KhanzaRepository {
    pub fn init_with_url(url: &str) -> sqlx::Result<Self> {
        Ok(Self {
            pool: MySqlPool::connect_lazy(url)?,
        })
    }
    pub async fn get_patient_by_code(&self, code: &str) -> sqlx::Result<KhanzaPatient> {
        get_patient_by_code(&self.pool, code).await
    }
    pub async fn get_medical_checkup_by_id(
        &self,
        code: &str,
    ) -> sqlx::Result<KhanzaMedicalCheckup> {
        get_medical_checkup_by_id(&self.pool, code).await
    }

    pub async fn get_employee_by_cred(
        &self,
        username: &str,
        password: &str,
    ) -> sqlx::Result<KhanzaEmployee> {
        get_employee_by_credential(&self.pool, username, password).await
    }
}
