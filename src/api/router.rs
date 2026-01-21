//! Main application router.
//!
//! This module defines the top-level router for the Kalshi Trader API.

use axum::Router;

use crate::state::AppState;

use super::resources::{health, proxy};

/// Creates the main application router with all routes configured.
pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/health", health::router())
        .nest("/proxy", proxy::router())
}
