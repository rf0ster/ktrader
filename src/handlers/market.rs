//! Market-related route handlers.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use crate::kalshi::resources::market::{GetMarketsParams, MarketStatus, MarketsResponse, MveFilter};
use crate::state::AppState;

/// Query parameters for GET /markets
#[derive(Debug, Deserialize)]
pub struct MarketsQuery {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub event_ticker: Option<String>,
    pub series_ticker: Option<String>,
    pub min_created_ts: Option<i64>,
    pub max_created_ts: Option<i64>,
    pub min_close_ts: Option<i64>,
    pub max_close_ts: Option<i64>,
    pub min_settled_ts: Option<i64>,
    pub max_settled_ts: Option<i64>,
    pub status: Option<String>,
    pub tickers: Option<String>,
    pub mve_filter: Option<String>,
}

impl MarketsQuery {
    fn into_params(self) -> GetMarketsParams {
        let mut params = GetMarketsParams::new();

        if let Some(limit) = self.limit {
            params = params.limit(limit);
        }
        if let Some(cursor) = self.cursor {
            params = params.cursor(cursor);
        }
        if let Some(event_ticker) = self.event_ticker {
            params = params.event_ticker(event_ticker);
        }
        if let Some(series_ticker) = self.series_ticker {
            params = params.series_ticker(series_ticker);
        }
        if let Some(ts) = self.min_created_ts {
            params = params.min_created_ts(ts);
        }
        if let Some(ts) = self.max_created_ts {
            params = params.max_created_ts(ts);
        }
        if let Some(ts) = self.min_close_ts {
            params = params.min_close_ts(ts);
        }
        if let Some(ts) = self.max_close_ts {
            params = params.max_close_ts(ts);
        }
        if let Some(ts) = self.min_settled_ts {
            params = params.min_settled_ts(ts);
        }
        if let Some(ts) = self.max_settled_ts {
            params = params.max_settled_ts(ts);
        }
        if let Some(status) = self.status {
            let market_status = match status.as_str() {
                "unopened" => Some(MarketStatus::Unopened),
                "open" => Some(MarketStatus::Open),
                "paused" => Some(MarketStatus::Paused),
                "closed" => Some(MarketStatus::Closed),
                "settled" => Some(MarketStatus::Settled),
                _ => None,
            };
            if let Some(s) = market_status {
                params = params.status(s);
            }
        }
        if let Some(tickers) = self.tickers {
            params = params.tickers(tickers);
        }
        if let Some(mve) = self.mve_filter {
            let filter = match mve.as_str() {
                "only" => Some(MveFilter::Only),
                "exclude" => Some(MveFilter::Exclude),
                _ => None,
            };
            if let Some(f) = filter {
                params = params.mve_filter(f);
            }
        }

        params
    }
}

/// Handler for GET /markets
pub async fn get_markets(
    State(state): State<AppState>,
    Query(query): Query<MarketsQuery>,
) -> Result<Json<MarketsResponse>, (StatusCode, String)> {
    let params = query.into_params();

    let markets = state
        .kalshi_client
        .market()
        .get_markets(params)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))?;

    Ok(Json(markets))
}
