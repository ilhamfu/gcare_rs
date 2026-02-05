use sqlx::PgConnection;

use crate::server::RouteResult;

pub async fn delete_education_by_id(conn: &mut PgConnection, id: i32) -> RouteResult<()> {
    let q = "delete from mc_education where id = $1";
    sqlx::query(q).bind(id).execute(conn).await?;
    Ok(())
}
