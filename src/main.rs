mod auth_sigv4;
mod config;
mod handlers;
mod s3_xml;
mod storage_fs;

use axum::{Router, extract::DefaultBodyLimit};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::info;

use crate::{
    config::StorageConfig,
    handlers::{AppState, handle_s3_request},
    storage_fs::FsObjectEngine,
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cfg = StorageConfig::from_env();
    let engine = FsObjectEngine::new(cfg.data_dir.clone())
        .expect("Failed to initialize Aetherial Storage directory");

    let addr = cfg.bind_addr;
    let state = Arc::new(AppState { cfg, engine });

    let app = Router::new()
        .fallback(handle_s3_request)
        .layer(DefaultBodyLimit::max(512 * 1024 * 1024))
        .with_state(state);

    info!("Aetherial Storage (S3-Compatible Engine) listening on http://{addr}");
    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to bind S3 port");
    axum::serve(listener, app)
        .await
        .expect("S3 server execution error");
}
