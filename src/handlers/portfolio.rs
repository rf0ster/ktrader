//! Portfolio-related route handlers.

use axum::{extract::State, http::StatusCode, Json};

use crate::kalshi::PortfolioBalance;
use crate::state::AppState;

/// Handler for GET /portfolio/balance
pub async fn get_portfolio_balance(
    State(state): State<AppState>,
) -> Result<Json<PortfolioBalance>, (StatusCode, String)> {
    let balance = state
        .kalshi_client
        .portfolio()
        .get_balance()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))?;

    Ok(Json(balance))
}
