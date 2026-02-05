use sqlx::PgConnection;

pub async fn set_user_person_from_employee_mapping_request(
    conn: &mut PgConnection,
    user_id: i32,
) -> sqlx::Result<()> {
    let q = "update users 
            set person_id = employee_mapping_request.employee_id 
        from employee_mapping_request 
        where employee_mapping_request.user_id = $1 and users.id = $1";

    sqlx::query(q).bind(user_id).execute(conn).await?;
    Ok(())
}
