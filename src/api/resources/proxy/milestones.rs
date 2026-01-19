//! Proxy handlers for Kalshi Milestones API endpoints.
//!
//! This module provides a 1-1 proxy to the Kalshi Milestones API:
//! - GET /milestones - List milestones with filtering
//! - GET /milestones/{milestone_id} - Get a single milestone

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};

use crate::kalshi::resources::milestones::{
    GetMilestonesParams, MilestoneResponse, MilestonesResponse,
};
use crate::state::AppState;

// =============================================================================
// HANDLERS
// =============================================================================

/// Handler for GET /milestones
///
/// Returns a list of milestones with optional filtering.
pub async fn get_milestones(
    State(state): State<AppState>,
    Query(params): Query<GetMilestonesParams>,
) -> Result<Json<MilestonesResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .milestones()
        .get_milestones(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /milestones/{milestone_id}
///
/// Returns a single milestone by ID.
pub async fn get_milestone(
    State(state): State<AppState>,
    Path(milestone_id): Path<String>,
) -> Result<Json<MilestoneResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .milestones()
        .get_milestone(&milestone_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// ROUTER
// =============================================================================

/// Creates a router for milestones proxy endpoints.
///
/// Mounts the following routes:
/// - GET / - List milestones
/// - GET /{milestone_id} - Get single milestone
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_milestones))
        .route("/{milestone_id}", get(get_milestone))
}
