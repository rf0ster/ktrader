//! Proxy handlers for Kalshi Live Data API endpoints.
//!
//! This module provides a 1-1 proxy to the Kalshi Live Data API:
//! - GET /live_data/{data_type}/milestone/{milestone_id} - Get live data for a milestone
//! - GET /live_data/batch - Get live data for multiple milestones

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};

use crate::kalshi::resources::live_data::{
    GetLiveDatasParams, LiveDataResponse, LiveDatasResponse,
};
use crate::state::AppState;

// =============================================================================
// HANDLERS
// =============================================================================

/// Handler for GET /live_data/{data_type}/milestone/{milestone_id}
///
/// Returns live data for a specific milestone.
pub async fn get_live_data(
    State(state): State<AppState>,
    Path((data_type, milestone_id)): Path<(String, String)>,
) -> Result<Json<LiveDataResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .live_data()
        .get_live_data(&data_type, &milestone_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /live_data/batch
///
/// Returns live data for multiple milestones.
pub async fn get_live_datas(
    State(state): State<AppState>,
    Query(params): Query<GetLiveDatasParams>,
) -> Result<Json<LiveDatasResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .live_data()
        .get_live_datas(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// ROUTER
// =============================================================================

/// Creates a router for live data proxy endpoints.
///
/// Mounts the following routes:
/// - GET /batch - Get live data for multiple milestones
/// - GET /{data_type}/milestone/{milestone_id} - Get live data for a specific milestone
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/batch", get(get_live_datas))
        .route("/{data_type}/milestone/{milestone_id}", get(get_live_data))
}
