use sqlx::PgConnection;

pub async fn update_employee_department(
    conn: &mut PgConnection,
    employee_id: i32,
    new_department_id: i32,
) -> sqlx::Result<()> {
    sqlx::query("update employee set department_id = $1 where person_id = $1")
        .bind(new_department_id)
        .bind(employee_id)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn update_employee_supervisor(
    conn: &mut PgConnection,
    employee_id: i32,
    new_supervisor_id: Option<i32>,
) -> sqlx::Result<()> {
    sqlx::query("update employee set supervisor_id = $1 where person_id = $2")
        .bind(new_supervisor_id)
        .bind(employee_id)
        .execute(conn)
        .await?;
    Ok(())
}
