//! Proxy handlers for Kalshi Search API endpoints.
//!
//! This module provides a 1-1 proxy to the Kalshi Search API:
//! - GET /search/tags_by_categories - Get tags organized by series categories
//! - GET /search/filters_by_sport - Get filters organized by sport

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};

use crate::kalshi::resources::search::{FiltersBySportsResponse, TagsByCategoriesResponse};
use crate::state::AppState;

// =============================================================================
// HANDLERS
// =============================================================================

/// Handler for GET /search/tags_by_categories
///
/// Returns tags organized by series categories.
pub async fn get_tags_by_categories(
    State(state): State<AppState>,
) -> Result<Json<TagsByCategoriesResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .search()
        .get_tags_by_categories()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /search/filters_by_sport
///
/// Returns filters organized by sport.
pub async fn get_filters_by_sport(
    State(state): State<AppState>,
) -> Result<Json<FiltersBySportsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .search()
        .get_filters_by_sport()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// ROUTER
// =============================================================================

/// Creates a router for search proxy endpoints.
///
/// Mounts the following routes:
/// - GET /tags_by_categories - Get tags organized by series categories
/// - GET /filters_by_sport - Get filters organized by sport
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/tags_by_categories", get(get_tags_by_categories))
        .route("/filters_by_sport", get(get_filters_by_sport))
}
