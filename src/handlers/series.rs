//! Series-related route handlers.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use crate::kalshi::resources::series::{GetSeriesParams, SeriesResponse};
use crate::state::AppState;

/// Query parameters for GET /series
#[derive(Debug, Deserialize)]
pub struct SeriesQuery {
    pub category: Option<String>,
    pub tags: Option<String>,
    pub include_product_metadata: Option<bool>,
    pub include_volume: Option<bool>,
}

impl SeriesQuery {
    fn into_params(self) -> GetSeriesParams {
        let mut params = GetSeriesParams::new();

        if let Some(category) = self.category {
            params = params.category(category);
        }
        if let Some(tags) = self.tags {
            params = params.tags(tags);
        }
        if let Some(include) = self.include_product_metadata {
            params = params.include_product_metadata(include);
        }
        if let Some(include) = self.include_volume {
            params = params.include_volume(include);
        }

        params
    }
}

/// Handler for GET /series
pub async fn get_series(
    State(state): State<AppState>,
    Query(query): Query<SeriesQuery>,
) -> Result<Json<SeriesResponse>, (StatusCode, String)> {
    let params = query.into_params();

    let series = state
        .kalshi_client
        .series()
        .get_series(params)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))?;

    Ok(Json(series))
}
