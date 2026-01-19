//! Kalshi Trader API
//!
//! This is the entry point for our Kalshi trading application.

mod config;
mod filters;
mod handlers;
mod kalshi;
mod logger;
mod state;
mod workflows;

use std::sync::Arc;

use axum::{routing::get, Router};

use config::load_config;
use handlers::{get_events, get_exchange_status, get_filtered_markets, get_markets, get_portfolio_balance, get_series};
use kalshi::KalshiClient;
use logger::init_logger;
use state::AppState;
use workflows::run_high_confidence_market_workflow;

async fn hello_world() -> &'static str {
    "Welcome to Kalshi Trader API"
}

#[tokio::main]
async fn main() {
    // Load configuration from config.json
    load_config();

    // Initialize logger based on KTRADE_LOG and KTRADE_LOG_LVL env vars
    let log = Arc::new(init_logger());
    log.info("Initializing Kalshi Trader API");
    log.info("Configuration loaded from config.json");

    let kalshi_client = KalshiClient::new().expect("Failed to create Kalshi client");
    log.info("Kalshi client created");

    let state = AppState::new(kalshi_client, log.clone());

    // Spawn workflows in background tasks
    tokio::spawn(run_high_confidence_market_workflow(
        state.kalshi_client.clone(),
        state.logger.clone(),
    ));

    let app = Router::new()
        .route("/", get(hello_world))
        .route("/events", get(get_events))
        .route("/exchange/status", get(get_exchange_status))
        .route("/filters/markets", get(get_filtered_markets))
        .route("/markets", get(get_markets))
        .route("/portfolio/balance", get(get_portfolio_balance))
        .route("/series", get(get_series))
        .with_state(state);
    log.info("Routes configured");

    let address = "0.0.0.0:3000";
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("Failed to bind to address");

    log.info(&format!("Server listening on http://{}", address));
    axum::serve(listener, app).await.expect("Server failed to start");
}
