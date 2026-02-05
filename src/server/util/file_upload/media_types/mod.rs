use std::{convert::Infallible, sync::Arc};

use mime::Mime;
use tempfile::NamedTempFile;

pub mod signature_file;

#[derive(Debug, Clone)]
pub struct FileConstraint {
    pub accepted_mime_type: Mime,
    pub max_size: usize,
    pub min_size: usize,
    pub max_file: usize,
    pub min_file: usize,
}

#[async_trait::async_trait]
pub trait MediaProcessor {
    const MEDIA_NAME: &'static str;
    const FILE_CONSTRAIN: FileConstraint;

    fn permanent_location(filename: &str) -> Result<String, Infallible>;
    fn permanent_url(filename: &str) -> Result<String, Infallible>;

    async fn post_upload(_file: &NamedTempFile) -> Result<(), Infallible> {
        Ok(())
    }
    async fn post_save(_file: &NamedTempFile) -> Result<(), Infallible> {
        Ok(())
    }
    async fn pre_save(_file: &NamedTempFile) -> Result<(), Infallible> {
        Ok(())
    }
}

pub struct MediaProc {
    pub(super) media_name: String,
    pub(super) file_constraint: FileConstraint,

    permanent_location: FileNameToUrlFn,
    permanent_uri: FileNameToUrlFn,

    post_upload: PostUploadFn,

    pre_save: PreSaveFn,
    post_save: PostSaveFn,
}

impl MediaProc {
    pub fn from<F: MediaProcessor>() -> Self {
        Self {
            media_name: F::MEDIA_NAME.to_owned(),
            file_constraint: F::FILE_CONSTRAIN.clone(),

            permanent_location: Arc::new(|name| F::permanent_location(name)),
            permanent_uri: Arc::new(|name| F::permanent_url(name)),

            post_upload: Arc::new(|file| Box::pin(F::post_upload(file))),
            pre_save: Arc::new(|file| Box::pin(F::post_upload(file))),
            post_save: Arc::new(|file| Box::pin(F::post_upload(file))),
        }
    }

    pub async fn post_upload(&self, temp: &NamedTempFile) -> Result<(), Infallible> {
        (self.post_upload)(temp).await
    }

    pub fn permanent_location(&self, name: &str) -> Result<String, Infallible> {
        (self.permanent_location)(name)
    }
    pub fn permanent_uri(&self, name: &str) -> Result<String, Infallible> {
        (self.permanent_uri)(name)
    }
}

type PostUploadFn = Arc<
    dyn for<'a> Fn(
            &'a NamedTempFile,
        ) -> std::pin::Pin<
            std::boxed::Box<dyn std::future::Future<Output = Result<(), Infallible>> + Send + 'a>,
        > + Send
        + Sync,
>;

type PreSaveFn = Arc<
    dyn for<'a> Fn(
            &'a NamedTempFile,
        ) -> std::pin::Pin<
            std::boxed::Box<dyn std::future::Future<Output = Result<(), Infallible>> + Send + 'a>,
        > + Send
        + Sync,
>;

type PostSaveFn = Arc<
    dyn for<'a> Fn(
            &'a NamedTempFile,
        ) -> std::pin::Pin<
            std::boxed::Box<dyn std::future::Future<Output = Result<(), Infallible>> + Send + 'a>,
        > + Send
        + Sync,
>;

type FileNameToUrlFn = Arc<dyn for<'a> Fn(&'a str) -> Result<String, Infallible> + Send + Sync>;
