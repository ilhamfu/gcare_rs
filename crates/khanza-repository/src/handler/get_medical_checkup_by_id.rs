use std::str::FromStr;

use chrono::{Local, NaiveDate};
use sqlx::{mysql::MySqlRow, MySqlPool, Row};

use crate::{types::KhanzaMedicalCheckupCode, KhanzaMedicalCheckup};

pub async fn handler(pool: &MySqlPool, code: &str) -> sqlx::Result<KhanzaMedicalCheckup> {
    let query = r#"
            select
                no_rawat,
                tgl_registrasi,
                jam_reg,
                no_rkm_medis
            from reg_periksa
            where no_rawat=?
        "#;

    sqlx::query(query)
        .bind(KhanzaMedicalCheckupCode::from_str(code).or(Err(sqlx::Error::RowNotFound))?)
        .try_map(|row: MySqlRow| {
            Ok(KhanzaMedicalCheckup {
                code: row.try_get("no_rawat")?,
                patient_code: row.try_get("no_rkm_medis")?,
                registrated_at: row
                    .try_get::<NaiveDate, _>("tgl_registrasi")?
                    .and_time(row.try_get("jam_reg")?)
                    .and_local_timezone(Local)
                    .latest()
                    .ok_or(sqlx::Error::ColumnDecode {
                        index: String::from("jam_periksa"),
                        source: Box::new(std::io::Error::new(std::io::ErrorKind::Unsupported,"error when parsing `tgl_registrasi` and `jam_reg` into `chrono::DateTime<Local>`")) 
                    })?,
            })
        })
        .fetch_one(pool)
        .await
}
