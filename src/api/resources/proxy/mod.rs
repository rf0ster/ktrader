//! Proxy API resources.
//!
//! This module provides a 1-1 proxy to the Kalshi API endpoints.
//! Each sub-module corresponds to a Kalshi API resource.

pub mod api_keys;
pub mod events;
pub mod exchange;
pub mod live_data;
pub mod market;
pub mod milestones;
pub mod portfolio;
pub mod search;
pub mod series;

use axum::Router;

use crate::state::AppState;

/// Creates a router for all proxy endpoints.
///
/// Mounts the following route groups:
/// - /api_keys/* - API key management
/// - /exchange/* - Exchange status, announcements, schedule
/// - /events/* - Events listing, details, metadata
/// - /live_data/* - Live data for milestones
/// - /markets/* - Market listing, details, orderbook, candlesticks, trades
/// - /milestones/* - Milestone listing and details
/// - /portfolio/* - Balance, orders, positions, settlements, fills, subaccounts
/// - /search/* - Tags and filters by category/sport
/// - /series/* - Series listing and details
/// - /series/{series_ticker}/events/* - Event candlesticks and forecast history
pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/api_keys", api_keys::router())
        .nest("/exchange", exchange::router())
        .nest("/events", events::router())
        .nest("/live_data", live_data::router())
        .nest("/markets", market::router())
        .nest("/milestones", milestones::router())
        .nest("/portfolio", portfolio::router())
        .nest("/search", search::router())
        .nest("/series", series::router())
        .route(
            "/series/{series_ticker}/events/{event_ticker}/candlesticks",
            axum::routing::get(events::get_event_candlesticks),
        )
        .route(
            "/series/{series_ticker}/events/{event_ticker}/forecast_percentile_history",
            axum::routing::get(events::get_forecast_percentile_history),
        )
}
