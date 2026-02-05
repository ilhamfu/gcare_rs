use sqlx::{postgres::PgRow, PgConnection, Row};

#[derive(Default)]
pub struct RequestMapEmployeeInput {
    pub request_token: String,
    pub user_id: i32,
    pub employee_id: i32,
}

pub async fn request_employee_mapping(
    conn: &mut PgConnection,
    input: RequestMapEmployeeInput,
) -> sqlx::Result<()> {
    sqlx::query(
        "insert into employee_mapping_request ( 
        request_token,
        user_id,
        employee_id
    ) values ($1,$2,$3) 
    on conflict (user_id) do update set 
        employee_id = excluded.employee_id, 
        request_token = excluded.request_token,
        accepted = NULL,
        validated_at = NULL,
        validated_by_id = NULL
    where employee_mapping_request.accepted = false",
    )
    .bind(input.request_token)
    .bind(input.user_id)
    .bind(input.employee_id)
    // .try_map(|row: PgRow| row.try_get("id"))
    .execute(conn)
    .await?;
    Ok(())
}
