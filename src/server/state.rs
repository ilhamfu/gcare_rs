use std::sync::Arc;

use axum::extract::State;
use gcare_khanza::KhanzaRepository;
use sqlx::PgPool;
use tracing::{error, trace};

use crate::{
    config::GcareConfig,
    server::util::file_upload::{self, media_types::signature_file::SignatureFile},
    ui::templates::BaseTemplate,
};

use super::util::file_upload::FileUploader;

pub struct AppRepoInner {
    pub pool: PgPool,
    pub khanza: Option<KhanzaRepository>,
    pub config: GcareConfig,
    pub base_template: BaseTemplate,
    pub upload_file: FileUploader,
}

#[derive(Clone)]
pub struct AppRepo(Arc<AppRepoInner>);

impl std::ops::Deref for AppRepo {
    type Target = AppRepoInner;
    fn deref(&self) -> &Self::Target {
        self.0.deref()
    }
}

pub type AppRepoState = State<AppRepo>;

impl AppRepo {
    pub async fn init() -> Self {
        trace!("Initializing app");
        let config = GcareConfig::init();
        trace!("Trying to connect to main database...");
        let pool = match sqlx::PgPool::connect(&config.main_database_uri).await {
            Ok(ok) => {
                trace!("Successfully connected to main database");
                ok
            }
            Err(err) => {
                error!(error=%err,"error when connecting to main database");
                panic!()
            }
        };

        let base_template = BaseTemplate {};

        trace!("Trying to connect to khanza database...");
        let khanza = None;
        // let khanza = match KhanzaRepository::try_init(&config.khanza_database_uri).await {
        //     Ok(val) => {
        //         trace!("Successfully connecting to khanza database");
        //         Some(val)
        //     }
        //     Err(err) => {
        //         warn!(error=%err,"cannot establish connection to khanza server");
        //         None
        //     }
        // };

        let mut upload = file_upload::FileUploader::default();

        upload.register::<SignatureFile>();

        // let useragent_parser = UserAgentParser::from_yaml("storages/helper/regex.yaml").unwrap();

        Self(Arc::new(AppRepoInner {
            config,
            khanza,
            pool,
            base_template,
            upload_file: upload,
        }))
    }
}
