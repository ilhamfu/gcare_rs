use sqlx::PgConnection;

use crate::dto::PrefixedFromRow;

use super::EducationTemplate;

pub async fn get_education_template_by_id(
    conn: &mut PgConnection,
    ed_id: i32,
) -> sqlx::Result<Option<EducationTemplate>> {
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
        from mc_education_template
        where id = $1"#,
    )
    .bind(ed_id)
    .try_map(|row| EducationTemplate::from_row_prefix(&row, "edu_temp"))
    .fetch_optional(conn)
    .await
}
