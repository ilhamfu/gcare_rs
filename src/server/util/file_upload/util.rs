use axum_extra::extract::multipart::Field;
use axum_extra::extract::Multipart;
use futures_util::Stream;
use std::pin::Pin;
use std::task::{Context, Poll};
use tempfile::NamedTempFile;

struct FieldStream {
    multipart: Multipart,
}

impl FieldStream {
    pub fn new(multipart: Multipart) -> Self {
        Self { multipart }
    }
}

impl Stream for FieldStream {
    type Item = tokio::io::Result<String>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();

        match futures_util::ready!(Pin::new(&mut this.multipart).next_field()) {
            Some(Ok(field)) => {
                if field.name().is_some_and(|item| item == "file") {
                    Poll::Ready(Some(process_field(field)))
                } else {
                    Poll::Ready(Some(Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "salah cuy",
                    ))))
                }
            }
            Some(Err(e)) => Poll::Ready(Some(Err(e))),
            None => Poll::Ready(None),
        }
    }
}
async fn process_field(mut field: Field) -> Result<NamedTempFile, Box<dyn std::error::Error>> {
    let content_type = field.content_type().map(String::from);

    let temp_file = tempfile::NamedTempFile::new_in("/storages/temp")?;
    let mut size = 0;

    let mut tokio_file = tokio::fs::File::from_std(temp_file.reopen()?);

    while let Some(chunk) = field.next().await.transpose()? {
        tokio_file.write_all(&chunk).await?;
        size += chunk.len();
    }

    tokio_file.flush().await?;

    Ok(TempFile {
        file: temp_file,
        size,
        mime_type: content_type,
    })
}
