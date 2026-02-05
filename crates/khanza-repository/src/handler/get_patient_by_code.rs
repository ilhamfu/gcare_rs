use sqlx::{mysql::MySqlRow, MySqlPool, Row};

use crate::KhanzaPatient;

pub async fn handler(pool: &MySqlPool, code: &str) -> sqlx::Result<KhanzaPatient> {
    let query = r#"
            select
                no_rkm_medis,
                nm_pasien,
                cast(jk as signed) jk,
                tgl_lahir,
                no_ktp
            from pasien
            where no_rkm_medis = ?
        "#;

    sqlx::query(query)
        .bind(code)
        .try_map(|row: MySqlRow| {
            Ok(KhanzaPatient {
                identity_number: row.try_get("no_ktp")?,
                code: row.try_get("no_rkm_medis")?,
                name: row.try_get("nm_pasien")?,
                sex: row.try_get("jk")?,
                birthdate: row.try_get("tgl_lahir")?,
            })
        })
        .fetch_one(pool)
        .await
}
