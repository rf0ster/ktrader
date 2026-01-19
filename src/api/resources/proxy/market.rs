//! Proxy handlers for Kalshi Market API endpoints.
//!
//! This module provides a 1-1 proxy to the Kalshi Market API:
//! - GET /markets - List markets with optional filtering
//! - GET /markets/{ticker} - Get a single market by ticker
//! - GET /markets/{ticker}/orderbook - Get market orderbook (authenticated)
//! - GET /markets/candlesticks - Batch get market candlestick data
//! - GET /markets/trades - Get market trades

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};

use crate::kalshi::resources::market::{
    BatchGetCandlesticksParams, BatchGetMarketCandlesticksResponse, GetMarketsParams,
    GetOrderbookParams, GetTradesParams, MarketResponse, MarketsResponse, OrderbookResponse,
    TradesResponse,
};
use crate::state::AppState;

// =============================================================================
// HANDLERS
// =============================================================================

/// Handler for GET /markets
///
/// Returns a list of markets with optional filtering.
pub async fn get_markets(
    State(state): State<AppState>,
    Query(params): Query<GetMarketsParams>,
) -> Result<Json<MarketsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .market()
        .get_markets(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /markets/{ticker}
///
/// Returns a single market by ticker.
pub async fn get_market(
    State(state): State<AppState>,
    Path(ticker): Path<String>,
) -> Result<Json<MarketResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .market()
        .get_market(&ticker)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /markets/{ticker}/orderbook
///
/// Returns the orderbook for a market (authenticated endpoint).
pub async fn get_orderbook(
    State(state): State<AppState>,
    Path(ticker): Path<String>,
    Query(params): Query<GetOrderbookParams>,
) -> Result<Json<OrderbookResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .market()
        .get_orderbook(&ticker, params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /markets/candlesticks
///
/// Returns candlestick data for multiple markets.
pub async fn batch_get_candlesticks(
    State(state): State<AppState>,
    Query(params): Query<BatchGetCandlesticksParams>,
) -> Result<Json<BatchGetMarketCandlesticksResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .market()
        .batch_get_candlesticks(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /markets/trades
///
/// Returns trades for markets.
pub async fn get_trades(
    State(state): State<AppState>,
    Query(params): Query<GetTradesParams>,
) -> Result<Json<TradesResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .market()
        .get_trades(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// ROUTER
// =============================================================================

/// Creates a router for market proxy endpoints.
///
/// Mounts the following routes:
/// - GET / - List markets
/// - GET /candlesticks - Batch get candlestick data
/// - GET /trades - Get trades
/// - GET /{ticker} - Get single market
/// - GET /{ticker}/orderbook - Get market orderbook
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_markets))
        .route("/candlesticks", get(batch_get_candlesticks))
        .route("/trades", get(get_trades))
        .route("/{ticker}", get(get_market))
        .route("/{ticker}/orderbook", get(get_orderbook))
}
