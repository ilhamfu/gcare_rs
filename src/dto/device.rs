use sqlx::Row;
use sqlx::{postgres::PgRow, PgConnection};

use super::{try_get_prefix, PrefixedFromRow};

pub async fn is_device_exists(
    connection: &mut PgConnection,
    device_id: &str,
) -> sqlx::Result<bool> {
    let a = sqlx::query(r#"SELECT COUNT(*)>0 as exists from devices where id = $1"#)
        .bind(device_id)
        .try_map(|row: PgRow| row.try_get("exists"))
        .fetch_one(connection)
        .await?;

    Ok(a)
}

pub struct CreateDeviceInput {
    pub id: String,
    pub name: Option<String>,
    pub user_agent: Option<String>,
    pub ip_address: Option<String>,
}

pub async fn create_and_get_device(
    connection: &mut PgConnection,
    input: CreateDeviceInput,
) -> sqlx::Result<Device> {
    sqlx::query(
        r#"insert into devices (id,name,user_agent,ip_address) 
                values ($1,$2,$3,$4)
                returning
                    id as device__id,
                    name as device__name,
                    user_agent as device__user_agent,
                    ip_address as device__ip_address"#,
    )
    .bind(input.id)
    .bind(input.name)
    .bind(input.user_agent)
    .bind(input.ip_address)
    .try_map(|row: PgRow| PrefixedFromRow::from_row_prefix(&row, "device"))
    .fetch_one(connection)
    .await
}

pub struct Device {
    pub id: String,
    pub name: Option<String>,
    pub user_agent: Option<String>,
    pub ip_address: Option<String>,
}

impl PrefixedFromRow for Device {
    fn from_row_prefix(row: &PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(&row, prefix, "id")?,
            name: try_get_prefix(&row, prefix, "name")?,
            user_agent: try_get_prefix(&row, prefix, "user_agent")?,
            ip_address: try_get_prefix(&row, prefix, "ip_address")?,
        })
    }
}

pub async fn get_device_by_id(
    connection: &mut PgConnection,
    device_id: &str,
) -> sqlx::Result<Option<Device>> {
    sqlx::query(
        r#"
        select 
            id as device__id,
            name as device__name,
            user_agent as device__user_agent,
            ip_address as device__ip_address
        from devices 
        where id = $1
    "#,
    )
    .bind(device_id)
    .try_map(|row| PrefixedFromRow::from_row_prefix(&row, "device"))
    .fetch_optional(connection)
    .await
}
