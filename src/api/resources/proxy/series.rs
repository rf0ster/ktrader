//! Proxy handlers for Kalshi Series API endpoints.
//!
//! This module provides a 1-1 proxy to the Kalshi Series API:
//! - GET /series - List series with optional filtering
//! - GET /series/{series_ticker} - Get a single series by ticker
//! - GET /series/fee_changes - Get series fee changes

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};

use crate::kalshi::resources::series::{
    GetSeriesByTickerParams, GetSeriesFeeChangesParams, GetSeriesParams, SeriesFeeChangesResponse,
    SeriesResponse, SingleSeriesResponse,
};
use crate::state::AppState;

// =============================================================================
// HANDLERS
// =============================================================================

/// Handler for GET /series
///
/// Returns a list of series with optional filtering.
pub async fn get_series(
    State(state): State<AppState>,
    Query(params): Query<GetSeriesParams>,
) -> Result<Json<SeriesResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .series()
        .get_series(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /series/{series_ticker}
///
/// Returns a single series by ticker.
pub async fn get_series_by_ticker(
    State(state): State<AppState>,
    Path(series_ticker): Path<String>,
    Query(params): Query<GetSeriesByTickerParams>,
) -> Result<Json<SingleSeriesResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .series()
        .get_series_by_ticker(&series_ticker, params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /series/fee_changes
///
/// Returns series fee changes.
pub async fn get_fee_changes(
    State(state): State<AppState>,
    Query(params): Query<GetSeriesFeeChangesParams>,
) -> Result<Json<SeriesFeeChangesResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .series()
        .get_series_fee_changes(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// ROUTER
// =============================================================================

/// Creates a router for series proxy endpoints.
///
/// Mounts the following routes:
/// - GET / - List series
/// - GET /fee_changes - Get series fee changes
/// - GET /{series_ticker} - Get single series
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_series))
        .route("/fee_changes", get(get_fee_changes))
        .route("/{series_ticker}", get(get_series_by_ticker))
}
