use std::convert::Infallible;

use mime::IMAGE_PNG;

use crate::server::util::file_upload::{media_types::FileConstraint, MediaProcessor};

pub struct SignatureFile;
#[async_trait::async_trait]
impl MediaProcessor for SignatureFile {
    const MEDIA_NAME: &'static str = "signature";
    const FILE_CONSTRAIN: FileConstraint = FileConstraint {
        accepted_mime_type: IMAGE_PNG,
        max_size: 2 * 1024 * 1024,
        min_size: 0,
        max_file: 1,
        min_file: 1,
    };

    fn permanent_location(filename: &str) -> Result<String, Infallible> {
        Ok(format!("storages/signatures/{}", filename))
    }
    fn permanent_url(filename: &str) -> Result<String, Infallible> {
        Ok(format!("/media/signature/{}", filename))
    }

    async fn post_upload(file: &tempfile::NamedTempFile) -> Result<(), std::convert::Infallible> {
        let command_status = tokio::process::Command::new("magick")
            .arg("convert")
            .arg(file.path())
            .args([
                "-trim",
                "+repage",
                "-resize",
                "1004x492>",
                "-gravity",
                "center",
                "-extent",
                "1024x512",
                "-transparent",
                "white",
            ])
            .arg(file.path())
            .status()
            .await
            .unwrap();

        if command_status.success() {
            Ok(())
        } else {
            panic!("error cuy")
        }
    }
}
