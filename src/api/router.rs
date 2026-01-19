//! Main application router.
//!
//! This module defines the top-level router for the Kalshi Trader API.

use axum::{routing::get, Router};

use crate::handlers::{
    get_events, get_exchange_status, get_filtered_markets, get_markets, get_portfolio_balance,
    get_series,
};
use crate::state::AppState;

use super::resources::{health, proxy};

/// Creates the main application router with all routes configured.
pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/health", health::router())
        .route("/events", get(get_events))
        .route("/exchange/status", get(get_exchange_status))
        .route("/filters/markets", get(get_filtered_markets))
        .route("/markets", get(get_markets))
        .route("/portfolio/balance", get(get_portfolio_balance))
        .route("/series", get(get_series))
        // Mount the proxy API
        .nest("/proxy", proxy::router())
}
