mod auth_sigv4;
mod cli;
mod config;
mod handlers;
mod s3_xml;
mod snapshot;
mod storage_fs;

use axum::{Router, routing::any};
use config::StorageConfig;
use handlers::{AppState, handle_s3_request};
use std::sync::Arc;
use storage_fs::FsObjectEngine;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    match cli::dispatch_cli(&args).await {
        Ok(true) => return,
        Ok(false) => {}
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }

    tracing_subscriber::fmt::init();
    let cfg = StorageConfig::from_env();
    let engine =
        FsObjectEngine::new(cfg.data_dir.clone()).expect("Failed to initialize storage directory");
    let bind_addr = cfg.bind_addr.clone();
    let state = Arc::new(AppState { cfg, engine });

    let app = Router::new()
        .route("/", any(handle_s3_request))
        .route("/{*path}", any(handle_s3_request))
        .with_state(state);

    let listener = TcpListener::bind(&bind_addr)
        .await
        .expect("Failed to bind S3 address");
    println!("aetherial-storage v1.0.0 listening on http://{}", bind_addr);
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
            println!("\nShutting down aetherial-storage gracefully...");
        })
        .await
        .expect("Server error");
}
