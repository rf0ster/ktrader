//! Proxy handlers for Kalshi Exchange API endpoints.
//!
//! This module provides a 1-1 proxy to the Kalshi Exchange API:
//! - GET /exchange/status
//! - GET /exchange/announcements
//! - GET /exchange/schedule
//! - GET /exchange/user_data_timestamp
//! - GET /series/fee_changes

use axum::{
    extract::{Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::Deserialize;

use crate::kalshi::{
    AnnouncementsResponse, ExchangeStatus, FeeChangesResponse, GetFeeChangesParams,
    ScheduleResponse, UserDataTimestampResponse,
};
use crate::state::AppState;

/// Query parameters for GET /series/fee_changes
#[derive(Debug, Deserialize)]
pub struct FeeChangesQuery {
    pub series_ticker: Option<String>,
    pub show_historical: Option<bool>,
}

impl From<FeeChangesQuery> for GetFeeChangesParams {
    fn from(query: FeeChangesQuery) -> Self {
        let mut params = GetFeeChangesParams::new();
        if let Some(ticker) = query.series_ticker {
            params = params.series_ticker(ticker);
        }
        if let Some(show) = query.show_historical {
            params = params.show_historical(show);
        }
        params
    }
}

/// Handler for GET /exchange/status
///
/// Returns the current exchange trading status.
pub async fn get_status(
    State(state): State<AppState>,
) -> Result<Json<ExchangeStatus>, (StatusCode, String)> {
    state
        .kalshi_client
        .exchange()
        .get_status()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /exchange/announcements
///
/// Returns all exchange-wide announcements.
pub async fn get_announcements(
    State(state): State<AppState>,
) -> Result<Json<AnnouncementsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .exchange()
        .get_announcements()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /exchange/schedule
///
/// Returns the exchange trading schedule.
pub async fn get_schedule(
    State(state): State<AppState>,
) -> Result<Json<ScheduleResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .exchange()
        .get_schedule()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /exchange/user_data_timestamp
///
/// Returns the timestamp of when user data was last updated.
pub async fn get_user_data_timestamp(
    State(state): State<AppState>,
) -> Result<Json<UserDataTimestampResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .exchange()
        .get_user_data_timestamp()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /series/fee_changes
///
/// Returns fee changes for series, optionally filtered by ticker.
pub async fn get_fee_changes(
    State(state): State<AppState>,
    Query(query): Query<FeeChangesQuery>,
) -> Result<Json<FeeChangesResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .exchange()
        .get_fee_changes(query.into())
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Creates a router for all exchange proxy endpoints.
///
/// Mounts the following routes:
/// - GET /status
/// - GET /announcements
/// - GET /schedule
/// - GET /user_data_timestamp
/// - GET /fee_changes
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/status", get(get_status))
        .route("/announcements", get(get_announcements))
        .route("/schedule", get(get_schedule))
        .route("/user_data_timestamp", get(get_user_data_timestamp))
        .route("/fee_changes", get(get_fee_changes))
}
