use sqlx::PgConnection;

use crate::server::util::file_upload;

use super::Media;

pub struct MarkMediasAsPermanent {
    pub media: Media,
}

impl MarkMediasAsPermanent {
    pub async fn perform_pg(
        self,
        conn: &mut PgConnection,
        fu: &file_upload::FileUploader,
    ) -> sqlx::Result<()> {
        let q = "update media set expired_at = null, uri = $2, filename = $3 where id = $1";

        let (permanent_uri, permanent_path) = fu.move_to_permanent(&self.media).await.unwrap();

        sqlx::query(q)
            .bind(self.media.id)
            .bind(permanent_uri)
            .bind(permanent_path)
            .execute(&mut *conn)
            .await?;
        // .bind();

        Ok(())
    }
}
