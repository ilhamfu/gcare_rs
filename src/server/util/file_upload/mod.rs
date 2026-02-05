use std::{any::TypeId, collections::BTreeMap, time::Duration};

use axum_extra::extract::{multipart::Field, Multipart};
use futures_util::StreamExt;
use tempfile::NamedTempFile;
use tokio::{io::AsyncWriteExt, time::sleep};

use crate::{
    dto::{NewMediaProperty, TempMedia, TemporaryMediaCreateInput},
    server::RouteResult,
};

use self::media_types::{MediaProc, MediaProcessor};

pub mod media_types;

#[derive(Default)]
pub struct FileUploader {
    file_map: BTreeMap<TypeId, MediaProc>,
    type_map: BTreeMap<String, TypeId>,
}

impl FileUploader {
    pub fn register<T: 'static + MediaProcessor>(&mut self) {
        let type_id = TypeId::of::<T>();
        self.file_map.insert(type_id, MediaProc::from::<T>());
        self.type_map.insert(T::MEDIA_NAME.to_owned(), type_id);
    }

    pub fn get(&self, media_type: &str) -> Option<&MediaProc> {
        self.type_map
            .get(media_type)
            .and_then(|tyd| self.file_map.get(tyd))
    }
    pub fn get_by<T: 'static>(&self) -> Option<&MediaProc> {
        self.file_map.get(&TypeId::of::<T>())
    }

    pub async fn move_to_permanent(&self, media: &TempMedia) -> RouteResult<NewMediaProperty> {
        let file: std::path::PathBuf = From::from(&media.filename);

        if !file.is_file() || !file.exists() {
            return Err(
                std::io::Error::new(std::io::ErrorKind::NotFound, "file not exists").into(),
            );
        }

        let media_type = self.get(&media.media_type).ok_or(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("media type {} is not registered", media.media_type),
        ))?;
        let file_name = file.file_name().and_then(|t| t.to_str()).unwrap();

        let (permanent_path, permanent_uri) = (
            media_type.permanent_location(file_name).unwrap(),
            media_type.permanent_uri(file_name).unwrap(),
        );

        tokio::fs::copy(&media.filename, &permanent_path).await?;

        Ok(NewMediaProperty {
            uri: permanent_uri,
            filename: permanent_path,
        })
    }

    pub async fn process_multipart(
        &self,
        media_type: &str,
        mut part: Multipart,
    ) -> RouteResult<Vec<TemporaryMediaCreateInput>> {
        let media_type = self.get(media_type).unwrap();

        let mut temp_list = Vec::new();

        while let Some(field) = part.next_field().await.unwrap() {
            if !field.name().is_some_and(|item| item == "file") {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "there are field other than `file`",
                )
                .into());
            }

            if temp_list.len() > media_type.file_constraint.max_file {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!(
                        "file count is greater than {}",
                        media_type.file_constraint.max_file
                    ),
                )
                .into());
            }

            let file = process_field(field).await.unwrap();
            sleep(Duration::from_secs(1)).await;

            if file.size > media_type.file_constraint.max_size
                && file.size < media_type.file_constraint.min_file
            {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!(
                        "file size is greater than {} or less than {}",
                        media_type.file_constraint.max_size, media_type.file_constraint.min_size
                    ),
                )
                .into());
            }

            temp_list.push(file);
        }

        if temp_list.len() < media_type.file_constraint.min_file {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "file count is less than {}",
                    media_type.file_constraint.min_file
                ),
            )
            .into());
        }
        let mut new_vec = Vec::new();

        for i in temp_list.into_iter() {
            media_type.post_upload(&i.file).await.unwrap();
            let file_name = format!(
                "{}.{}",
                chrono::Local::now().timestamp(),
                mime_guess::get_mime_extensions(&media_type.file_constraint.accepted_mime_type)
                    .and_then(|items| items.first())
                    .unwrap(),
            );
            let file_path = format!("storages/upload/{file_name}");
            let size = tokio::fs::copy(&i.file, &file_path).await.unwrap();

            new_vec.push(TemporaryMediaCreateInput {
                filename: file_path,
                mime_type: media_type.file_constraint.accepted_mime_type.to_string(),
                uri: format!("/temp/{file_name}"),
                media_type: media_type.media_name.to_owned(),
                size: size as i32,
                expired_at: chrono::Local::now()
                    .checked_add_signed(chrono::Duration::minutes(10))
                    .unwrap(),
            })
        }
        Ok(new_vec)
    }
}

struct TempFile {
    pub(super) file: NamedTempFile,
    pub(super) size: usize,
    pub(super) mime_type: Option<String>,
}

async fn process_field(mut field: Field) -> Result<TempFile, Box<dyn std::error::Error>> {
    let content_type = field.content_type().map(String::from);

    let temp_file = tempfile::NamedTempFile::new_in("storages/temp")?;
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
