//! Filter-related route handlers.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use crate::filters::{nba_games, NbaGame, NbaGamesParams};
use crate::state::AppState;

/// Query parameters for GET /filters/nba_games
#[derive(Debug, Deserialize)]
pub struct NbaGamesQuery {
    /// Minimum yes ask price in dollars (e.g., "0.50")
    pub min_yes_ask_dollars: Option<f64>,
    /// Only include active markets (status = "ACTIVE")
    pub active_only: Option<bool>,
}

impl NbaGamesQuery {
    fn into_params(self) -> NbaGamesParams {
        let mut params = NbaGamesParams::new();
        if let Some(price) = self.min_yes_ask_dollars {
            params = params.min_yes_ask_dollars(price);
        }
        if let Some(true) = self.active_only {
            params = params.active_only(true);
        }
        params
    }
}

/// Handler for GET /filters/nba_games
pub async fn get_nba_games(
    State(state): State<AppState>,
    Query(query): Query<NbaGamesQuery>,
) -> Result<Json<Vec<NbaGame>>, (StatusCode, String)> {
    let params = query.into_params();

    let games = nba_games(&state.kalshi_client, params)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))?;

    Ok(Json(games))
}
