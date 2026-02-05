use super::{
    super::{PrefixedFromRow, UtcDateTime},
    Session,
};
use sqlx::PgConnection;

pub struct CreateEmptySessionInput {
    pub id: String,
    pub device_id: String,
    pub issued_at: UtcDateTime,
}

pub async fn create_and_get_empty_session(
    conn: &mut PgConnection,
    input: CreateEmptySessionInput,
) -> sqlx::Result<Session> {
    sqlx::query(
        r#"
        insert into sessions (
            id,
            user_id,
            device_id,
            issued_at,
            invalidated_at,
            payload
        ) values (
            $1,
            NULL,
            $2,
            $3,
            NULL,
            NULL
        ) returning
            id as session__id,
            user_id as session__user_id,
            device_id as session__device_id,
            expired_at as session__expired_at,
            issued_at as session__issued_at,
            invalidated_at as session__invalidated_at,
            payload as session__payload
    "#,
    )
    .bind(&input.id)
    .bind(input.device_id)
    .bind(input.issued_at)
    .try_map(|row| PrefixedFromRow::from_row_prefix(&row, "session"))
    .fetch_one(conn)
    .await
}
