use std::net::SocketAddr;

use axum::{extract::DefaultBodyLimit, middleware::from_fn_with_state};
use axum_client_ip::RightmostForwarded;
use axum_extra::routing::RouterExt;
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::services::ServeDir;
use tracing::trace;
use util::redirect_new_user::{new_user_only, redirect_new_user};

use self::{route::DashboardRoute, state::AppRepo, util::session::session_middleware};

pub mod errors;
pub mod route;
pub mod state;

mod service;
pub mod util;

pub type RouteResult<T> = Result<T, errors::Error>;
pub type IpExtractor = Option<RightmostForwarded>;

pub async fn start_server() {
    let app = AppRepo::init().await;
    let listener = TcpListener::bind(&app.config.socket).await.unwrap();

    trace!(
        "Server running at {}:{}",
        app.config.socket.0,
        app.config.socket.1
    );
    axum::serve(
        listener,
        create_app(app).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap()
}

fn create_app(app: AppRepo) -> axum::routing::Router {
    axum::routing::Router::new()
        .nest_service("/assets", ServeDir::new("assets"))
        .merge(
            axum::Router::new()
                // Dashboard route
                .typed_get(|DashboardRoute| async { "Ok" })
                .merge(
                    axum::Router::new()
                        .typed_post(service::extra::upload::process)
                        .layer(
                            ServiceBuilder::new()
                                .layer(DefaultBodyLimit::disable())
                                .layer(tower_http::limit::RequestBodyLimitLayer::new(
                                    1024 * 1024 * 100,
                                )),
                        ),
                )
                // Login
                .typed_get(service::auth::login::page)
                .typed_post(service::auth::login::process)
                // Register
                .typed_get(service::auth::register::page)
                .typed_post(service::auth::register::process)
                // New User Page
                .merge(
                    axum::Router::new()
                        .typed_get(service::auth::new_user::page)
                        .typed_get(service::auth::new_user::employee::page)
                        .typed_post(service::auth::new_user::employee::process)
                        .typed_get(service::auth::new_user::employee::selected_employee_partial)
                        .route_layer(from_fn_with_state(app.clone(), new_user_only)),
                )
                // Partial
                .typed_get(service::employee::dialog::partial)
                .typed_get(service::department::dialog::partial)
                .typed_get(service::auth::logout::process)
                .merge(
                    axum::Router::new()
                        .typed_get(service::medical_checkup::collection::page)
                        .typed_get(service::medical_checkup::detail::page)
                        // Initial Study
                        .typed_get(service::medical_checkup::initial_study::detail::page)
                        .typed_get(service::medical_checkup::initial_study::create::page)
                        .typed_post(service::medical_checkup::initial_study::create::process)
                        // Education
                        .typed_get(service::medical_checkup::education::list::page)
                        .typed_get(service::medical_checkup::education::create::page)
                        .typed_post(service::medical_checkup::education::create::process)
                        .typed_get(service::medical_checkup::education::create_many::page)
                        .typed_post(service::medical_checkup::education::create_many::process)
                        .typed_get(service::medical_checkup::education::verify::page)
                        .typed_post(service::medical_checkup::education::verify::process)
                        .typed_post(service::medical_checkup::education::delete::process)
                        //Employee
                        .typed_get(service::employee::list::page)
                        .typed_get(service::employee::detail::page)
                        .typed_post(service::employee::detail::update_department_process)
                        .typed_post(service::employee::detail::update_supervisor_process)
                        .typed_get(service::employee::mapping_request::page)
                        .typed_post(service::employee::mapping_request::accept_process)
                        // .typed_get(service::employee::schedule::page)
                        // Templates
                        .typed_get(service::template::partial_list::partial)
                        .typed_get(service::template::partial_item::partial)
                        .typed_get(service::template::create::page)
                        .typed_post(service::template::create::process)
                        .route_layer(from_fn_with_state(app.clone(), redirect_new_user)),
                )
                // Medical Checkup
                // Validation
                .layer(
                    ServiceBuilder::new()
                        .layer(from_fn_with_state(app.clone(), session_middleware)),
                ),
        )
        .typed_post(service::live_validation::username::username_is_not_exists)
        .typed_post(service::live_validation::username::email_is_not_exists)
        .layer(
            ServiceBuilder::new()
                .layer(tower_http::trace::TraceLayer::new_for_http())
                .layer(tower_cookies::CookieManagerLayer::new()),
        )
        .with_state(app)
}
