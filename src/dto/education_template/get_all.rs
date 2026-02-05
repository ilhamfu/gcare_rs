use sqlx::PgConnection;

use crate::dto::PrefixedFromRow;

use super::EducationTemplate;

pub async fn get_all_education_templates(
    conn: &mut PgConnection,
    name_like: &str,
) -> sqlx::Result<Vec<EducationTemplate>> {
    sqlx::query(
        r#"select 
            id as edu_temp__id,
            title as edu_temp__title,
            method as edu_temp__method,
            other_method as edu_temp__other_method,
            topic as edu_temp__topic,
            description as edu_temp__description,
            media as edu_temp__media,
            other_media as edu_temp__other_media,
            media_code as edu_temp__media_code
        from mc_education_template where title like $1
        limit 10
    "#,
    )
    .bind(format!("%{name_like}%"))
    .try_map(|row| EducationTemplate::from_row_prefix(&row, "edu_temp"))
    .fetch_all(conn)
    .await
}
