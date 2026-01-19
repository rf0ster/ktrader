//! Proxy handlers for Kalshi Events API endpoints.
//!
//! This module provides a 1-1 proxy to the Kalshi Events API:
//! - GET /events - List events with optional filtering
//! - GET /events/multivariate - List multivariate events
//! - GET /events/{event_ticker} - Get a single event by ticker
//! - GET /events/{event_ticker}/metadata - Get event metadata
//! - GET /series/{series_ticker}/events/{event_ticker}/candlesticks - Get event candlesticks
//! - GET /series/{series_ticker}/events/{event_ticker}/forecast_percentile_history - Get forecast percentile history

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};

use crate::kalshi::resources::events::{
    EventCandlesticksResponse, EventMetadataResponse, EventResponse, EventsResponse,
    ForecastPercentilesHistoryResponse, GetEventCandlesticksParams, GetEventParams,
    GetEventsParams, GetForecastPercentileHistoryParams, GetMultivariateEventsParams,
    MultivariateEventsResponse,
};
use crate::state::AppState;

// =============================================================================
// HANDLERS
// =============================================================================

/// Handler for GET /events
///
/// Returns a list of events with optional filtering.
pub async fn get_events(
    State(state): State<AppState>,
    Query(params): Query<GetEventsParams>,
) -> Result<Json<EventsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .events()
        .get_events(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /events/multivariate
///
/// Returns a list of multivariate events.
pub async fn get_multivariate_events(
    State(state): State<AppState>,
    Query(params): Query<GetMultivariateEventsParams>,
) -> Result<Json<MultivariateEventsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .events()
        .get_multivariate_events(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /events/{event_ticker}
///
/// Returns a single event by ticker.
pub async fn get_event(
    State(state): State<AppState>,
    Path(event_ticker): Path<String>,
    Query(params): Query<GetEventParams>,
) -> Result<Json<EventResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .events()
        .get_event(&event_ticker, params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /events/{event_ticker}/metadata
///
/// Returns metadata for an event.
pub async fn get_event_metadata(
    State(state): State<AppState>,
    Path(event_ticker): Path<String>,
) -> Result<Json<EventMetadataResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .events()
        .get_event_metadata(&event_ticker)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /series/{series_ticker}/events/{event_ticker}/candlesticks
///
/// Returns candlestick data for an event (authenticated endpoint).
pub async fn get_event_candlesticks(
    State(state): State<AppState>,
    Path((series_ticker, event_ticker)): Path<(String, String)>,
    Query(params): Query<GetEventCandlesticksParams>,
) -> Result<Json<EventCandlesticksResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .events()
        .get_event_candlesticks(&series_ticker, &event_ticker, params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /series/{series_ticker}/events/{event_ticker}/forecast_percentile_history
///
/// Returns forecast percentile history for an event (authenticated endpoint).
pub async fn get_forecast_percentile_history(
    State(state): State<AppState>,
    Path((series_ticker, event_ticker)): Path<(String, String)>,
    Query(params): Query<GetForecastPercentileHistoryParams>,
) -> Result<Json<ForecastPercentilesHistoryResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .events()
        .get_forecast_percentile_history(&series_ticker, &event_ticker, params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// ROUTER
// =============================================================================

/// Creates a router for events proxy endpoints.
///
/// Mounts the following routes:
/// - GET / - List events
/// - GET /multivariate - List multivariate events
/// - GET /{event_ticker} - Get single event
/// - GET /{event_ticker}/metadata - Get event metadata
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_events))
        .route("/multivariate", get(get_multivariate_events))
        .route("/{event_ticker}", get(get_event))
        .route("/{event_ticker}/metadata", get(get_event_metadata))
}
