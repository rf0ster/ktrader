//! Filter-related route handlers.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use crate::filters::{filter_markets, FilteredMarket, MarketsFilterParams};
use crate::kalshi::resources::market::GetMarketsParams;
use crate::state::AppState;

/// Query parameters for GET /filters/markets
#[derive(Debug, Deserialize)]
pub struct MarketsFilterQuery {
    /// Series ticker to filter by (e.g., "KXNBAGAME")
    pub series_ticker: Option<String>,
    /// Minimum yes ask price in dollars (e.g., "0.50")
    pub min_yes_ask_dollars: Option<f64>,
    /// Only include active markets (status = "ACTIVE")
    pub active_only: Option<bool>,
}

/// Handler for GET /filters/markets
pub async fn get_filtered_markets(
    State(state): State<AppState>,
    Query(query): Query<MarketsFilterQuery>,
) -> Result<Json<Vec<FilteredMarket>>, (StatusCode, String)> {
    // Build API query params (series_ticker is used for the API call)
    let mut api_params = GetMarketsParams::new();
    if let Some(ref series_ticker) = query.series_ticker {
        api_params = api_params.series_ticker(series_ticker);
    }

    // Fetch markets from Kalshi API
    let response = state
        .kalshi_client
        .market()
        .get_markets(api_params)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))?;

    // Build filter params for business logic filtering
    let mut filter_params = MarketsFilterParams::new();
    if let Some(price) = query.min_yes_ask_dollars {
        filter_params = filter_params.min_yes_ask_dollars(price);
    }
    if let Some(true) = query.active_only {
        filter_params = filter_params.active_only(true);
    }

    // Apply filter to fetched markets
    let filtered = filter_markets(response.markets, filter_params);

    Ok(Json(filtered))
}
