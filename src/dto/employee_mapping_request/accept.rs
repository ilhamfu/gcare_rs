use sqlx::PgConnection;

pub async fn accept_employee_mapping_request(
    conn: &mut PgConnection,
    id: i32,
    validated_by: i32,
) -> sqlx::Result<()> {
    let q = "update employee_mapping_request set accepted = true,validated_by_id = $1, validated_at = NOW() where user_id = $2";

    sqlx::query(q)
        .bind(validated_by)
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}
