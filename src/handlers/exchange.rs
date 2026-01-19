//! Exchange-related route handlers.

use axum::{extract::State, http::StatusCode, Json};

use crate::kalshi::ExchangeStatus;
use crate::state::AppState;

/// Handler for GET /exchange/status
pub async fn get_exchange_status(
    State(state): State<AppState>,
) -> Result<Json<ExchangeStatus>, (StatusCode, String)> {
    let status = state
        .kalshi_client
        .exchange()
        .get_status()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))?;

    Ok(Json(status))
}
