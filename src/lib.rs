use anyhow::Context;
use axum::serve;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::info;
use tracing_panic::panic_hook;
use tracing_subscriber::{filter::EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::{Config, DatabaseConfig, ServerConfig, get_env};

pub mod config;
pub mod controllers;
pub mod db;
pub mod error;
pub mod middlewares;
pub mod routes;
pub mod state;

pub async fn run() -> anyhow::Result<()> {
    let config: Config = config::load_toml_cfg().context("Cannot load config!")?;
    info!("config :\n{config:?}");

    let app_state = state::init_app_state(config.clone()).await;
    let app = routes::init_routes(app_state);

    //let addr = config.server.addr();
    let socket = SocketAddr::new(config.server.ip, config.server.port);
    let listener = TcpListener::bind(&socket).await?;
    info!("Listening on {}", &socket);
    serve(listener, app.into_make_service()).await?;
    Ok(())
}

/// * registers a [`tracing_subscriber::fmt::Subscriber`]
/// * registers a [`tracing_panic::panic_hook`]
/// The function respects the `RUST_LOG` if set
/// or defaults to filtering spans and events
/// with level
/// [`tracing_subscriber::filter::LevelFilter::INFO`] and higher.
pub fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new("info"))
        .unwrap();
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(filter)
        .init();
    std::panic::set_hook(Box::new(panic_hook));
}
