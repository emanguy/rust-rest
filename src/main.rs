use crate::config::config;
use axum::Router;
use axum::extract::State;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::*;

mod api;
mod db;
mod domain;
mod dto;
mod logging;
mod persistence;
mod routing_utils;

mod config;
mod external_connections;
#[cfg(test)]
mod integration_test;

/// Global data store which is shared among HTTP routes
pub struct SharedData {
    pub ext_cxn: persistence::ExternalConnectivity,
}

/// Type alias for the extractor used to get access to the global app state
type AppState = State<Arc<SharedData>>;

#[tokio::main]
async fn main() {
    let app_config = config();
    println!("Configuration loaded: {app_config:#?}");
    logging::setup_logging_and_tracing(
        logging::init_env_filter(&app_config.log_level),
        Some(logging::init_exporters(
            &app_config.tracing.span_url,
            &app_config.tracing.metric_url,
        )),
    );

    let sqlx_db_connection = db::connect_sqlx(&app_config.database).await;
    let ext_cxn = persistence::ExternalConnectivity::new(sqlx_db_connection);

    let router = Router::new()
        .nest("/users", api::user::user_routes())
        .nest("/tasks", api::todo::task_routes())
        .nest("/tracing-demo", api::tracing_prop::tracing_routes())
        .merge(api::swagger_main::build_documentation())
        .with_state(Arc::new(SharedData { ext_cxn }));
    let router = logging::attach_tracing_http(router);

    info!("Starting server.");
    let network_listener = match TcpListener::bind(&"0.0.0.0:8080").await {
        Ok(listener) => listener,
        Err(bind_err) => panic!("Could not listen on requested port! {}", bind_err),
    };
    axum::serve(network_listener, router.into_make_service())
        .await
        .unwrap();
}
