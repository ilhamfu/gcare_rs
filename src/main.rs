use clap::Parser;
use config::GcareConfig;
use dto::create_admin_user;
use server::start_server;
use tracing::{debug, level_filters};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer};
use util::hash_password;
//
mod config;
mod dto;
mod server;
mod ui;
mod util;

#[derive(clap::Parser)]
#[command(version,about,long_about=None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Subcommand>,
}

#[derive(clap::Subcommand)]
enum Subcommand {
    Run,
    CreateAdmin { username: String },
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(EnvFilter::new(
            "gcare=trace,tower_http=debug,axum::rejection=trace,debug",
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();
    let cli = Cli::parse();
    match cli.command {
        Some(Subcommand::Run) => {
            start_server().await;
        }
        Some(Subcommand::CreateAdmin { username }) => {
            let email = inquire::Text::new("Email:").prompt().unwrap();
            let password = inquire::Password::new("Password:").prompt().unwrap();
            let hashed_password = hash_password(&password).unwrap();

            let config = GcareConfig::init();
            let pool = sqlx::PgPool::connect(&config.main_database_uri)
                .await
                .unwrap();

            let mut conn = pool.begin().await.unwrap();
            create_admin_user(&mut conn, &username, &email, &hashed_password)
                .await
                .unwrap();
            conn.commit().await.unwrap();
        }
        None => {}
    }
}
