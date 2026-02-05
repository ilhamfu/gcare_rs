use sqlx::PgConnection;

#[derive(Default)]
pub struct EducationVerfiyInput {
    pub education_ids: Vec<i32>,
    pub signature_media_id: i32,
    pub verified_by_id: i32,
}

pub async fn verify_educations(
    conn: &mut PgConnection,
    input: EducationVerfiyInput,
) -> sqlx::Result<()> {
    sqlx::query(
        r#"update mc_education edu set 
            verified_by_id = $1,
            verified_at = NOW(),
            signature_media_id = $2 
        
        where id = ANY($3)"#,
    )
    .bind(input.verified_by_id)
    .bind(input.signature_media_id)
    .bind(input.education_ids)
    .execute(conn)
    .await?;
    Ok(())
}
