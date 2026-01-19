//! Kalshi Trader API
//!
//! This is the entry point for our Kalshi trading application.

mod filters;
mod handlers;
mod kalshi;
mod logger;
mod state;

use axum::{routing::get, Router};

use handlers::{get_events, get_exchange_status, get_markets, get_nba_games, get_portfolio_balance, get_series};
use kalshi::KalshiClient;
use logger::{init_logger};
use state::AppState;

async fn hello_world() -> &'static str {
    "Welcome to Kalshi Trader API"
}

#[tokio::main]
async fn main() {
    // Initialize logger based on KTRADE_LOG and KTRADE_LOG_LVL env vars
    let log = init_logger();
    log.info("Initializing Kalshi Trader API");

    let kalshi_client = KalshiClient::new().expect("Failed to create Kalshi client");
    log.info("Kalshi client created");

    let state = AppState::new(kalshi_client);

    let app = Router::new()
        .route("/", get(hello_world))
        .route("/events", get(get_events))
        .route("/exchange/status", get(get_exchange_status))
        .route("/filters/nba_games", get(get_nba_games))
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
