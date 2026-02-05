use sqlx::{mysql::MySqlRow, MySqlPool, Row};

use crate::KhanzaEmployee;

pub async fn handler(
    pool: &MySqlPool,
    username: &str,
    password: &str,
) -> sqlx::Result<KhanzaEmployee> {
    let query = r#"
            select
                p.nik,
                p.nama,
                cast(p.jk as signed) jk,
                p.tgl_lahir,
                p.no_ktp
            from user u
            inner join pegawai p on p.nik = aes_decrypt(u.id_user,'nur')
            where 
                u.id_user  = aes_encrypt(?,'nur') 
                and u.password = aes_encrypt(?,'windi')
        "#;

    sqlx::query(query)
        .bind(username)
        .bind(password)
        .try_map(|row: MySqlRow| {
            Ok(KhanzaEmployee {
                identity_number: row.try_get("no_ktp")?,
                code: row.try_get("nik")?,
                name: row.try_get("nama")?,
                sex: row.try_get("jk")?,
                birthdate: row.try_get("tgl_lahir")?,
            })
        })
        .fetch_one(pool)
        .await
}
