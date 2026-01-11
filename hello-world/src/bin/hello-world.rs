use reqwest::Client;
use std::process::ExitCode;
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::{Instant, interval};

use axum::{
    Json, Router,
    http::{HeaderValue, StatusCode, header},
    routing::get,
    extract::State
};
use clap::Parser;
use hello_world::config::Args;
use tower_http::set_header::SetResponseHeaderLayer;


#[derive(Clone, Debug)]
struct AppState {
    region: String,
}

#[tokio::main]
async fn main() -> eyre::Result<ExitCode> {
    let args = Args::parse();
    let state = AppState {
        region: args.region.clone(),
    };

    let app = Router::new()
        .route("/", get(root))
        // .route("/setNodesAddress", post(set_nodes_addr))
        .route("/health", get(healthy))
        .route("/here", get(here))
        .with_state(state)
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ));

    let listener = tokio::net::TcpListener::bind(args.bind_addr).await.unwrap();
    println!("Starting orchestration server on {}", args.bind_addr);
    axum::serve(listener, app).await.unwrap();
    return Ok(ExitCode::SUCCESS);
}

async fn root() -> &'static str {
    "Hello World!"
}

async fn healthy() -> (StatusCode, String) {
    (StatusCode::OK, "healthy".to_string())
}

async fn here(State(state): State<AppState>) -> (StatusCode, String) {
    println!("i am here from println in region: {:}", state.region);
    // tracing::info!("i am here");
    (StatusCode::OK, format!("i am here from region: {:}", state.region))
}
