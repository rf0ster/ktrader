//! Events-related route handlers.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use crate::kalshi::resources::events::{EventsResponse, EventStatus, GetEventsParams};
use crate::state::AppState;

/// Query parameters for GET /events
#[derive(Debug, Deserialize)]
pub struct EventsQuery {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub status: Option<String>,
    pub series_ticker: Option<String>,
    pub with_nested_markets: Option<bool>,
    pub with_milestones: Option<bool>,
    pub min_close_ts: Option<i64>,
}

impl EventsQuery {
    fn into_params(self) -> GetEventsParams {
        let mut params = GetEventsParams::new();

        if let Some(limit) = self.limit {
            params = params.limit(limit);
        }
        if let Some(cursor) = self.cursor {
            params = params.cursor(cursor);
        }
        if let Some(status) = self.status {
            let event_status = match status.as_str() {
                "open" => Some(EventStatus::Open),
                "closed" => Some(EventStatus::Closed),
                "settled" => Some(EventStatus::Settled),
                _ => None,
            };
            if let Some(s) = event_status {
                params = params.status(s);
            }
        }
        if let Some(series_ticker) = self.series_ticker {
            params = params.series_ticker(series_ticker);
        }
        if let Some(with_nested) = self.with_nested_markets {
            params = params.with_nested_markets(with_nested);
        }
        if let Some(with_milestones) = self.with_milestones {
            params = params.with_milestones(with_milestones);
        }
        if let Some(ts) = self.min_close_ts {
            params = params.min_close_ts(ts);
        }

        params
    }
}

/// Handler for GET /events
pub async fn get_events(
    State(state): State<AppState>,
    Query(query): Query<EventsQuery>,
) -> Result<Json<EventsResponse>, (StatusCode, String)> {
    let params = query.into_params();

    let events = state
        .kalshi_client
        .events()
        .get_events(params)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))?;

    Ok(Json(events))
}
