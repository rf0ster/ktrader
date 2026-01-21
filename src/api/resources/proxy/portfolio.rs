//! Proxy handlers for Kalshi Portfolio API endpoints.
//!
//! This module provides a 1-1 proxy to the Kalshi Portfolio API:
//! - GET /portfolio/balance - Get account balance
//! - GET /portfolio/orders - List orders
//! - POST /portfolio/orders - Create order
//! - GET /portfolio/orders/{order_id} - Get order
//! - DELETE /portfolio/orders/{order_id} - Cancel order
//! - POST /portfolio/orders/batched - Batch create orders
//! - DELETE /portfolio/orders/batched - Batch cancel orders
//! - POST /portfolio/orders/{order_id}/amend - Amend order
//! - POST /portfolio/orders/{order_id}/decrease - Decrease order
//! - GET /portfolio/orders/queue_positions - Get queue positions
//! - GET /portfolio/orders/{order_id}/queue_position - Get order queue position
//! - GET /portfolio/order_groups - List order groups
//! - POST /portfolio/order_groups/create - Create order group
//! - GET /portfolio/order_groups/{order_group_id} - Get order group
//! - DELETE /portfolio/order_groups/{order_group_id} - Delete order group
//! - PUT /portfolio/order_groups/{order_group_id}/reset - Reset order group
//! - GET /portfolio/positions - Get positions
//! - GET /portfolio/settlements - Get settlements
//! - GET /portfolio/summary/total_resting_order_value - Get resting order value
//! - GET /portfolio/fills - Get fills
//! - POST /portfolio/subaccounts - Create subaccount
//! - GET /portfolio/subaccounts - Get subaccount count
//! - POST /portfolio/subaccounts/transfer - Create subaccount transfer
//! - GET /portfolio/subaccounts/balances - Get subaccount balances
//! - GET /portfolio/subaccounts/transfers - Get subaccount transfers

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post, put},
    Json, Router,
};

use crate::kalshi::resources::portfolio::{
    AmendOrderRequest, AmendOrderResponse, BatchCancelOrdersRequest, BatchCancelOrdersResponse,
    BatchCreateOrdersRequest, BatchCreateOrdersResponse, CancelOrderResponse,
    CreateOrderGroupRequest, CreateOrderGroupResponse, CreateOrderRequest, CreateOrderResponse,
    CreateSubaccountResponse, DecreaseOrderRequest, DecreaseOrderResponse, FillsResponse,
    GetFillsParams, GetOrdersParams, GetPositionsParams, GetQueuePositionsParams,
    GetSettlementsParams, GetSubaccountTransfersParams, OrderGroupResponse, OrderGroupsResponse,
    OrderResponse, OrdersResponse, PortfolioBalance, PositionsResponse, QueuePositionResponse,
    QueuePositionsResponse, RestingOrderValueResponse, SettlementsResponse,
    SubaccountBalancesResponse, SubaccountTransferRequest, SubaccountTransfersResponse,
    SubaccountsResponse,
};
use crate::state::AppState;

// =============================================================================
// BALANCE HANDLERS
// =============================================================================

/// Handler for GET /portfolio/balance
///
/// Returns the account balance.
pub async fn get_balance(
    State(state): State<AppState>,
) -> Result<Json<PortfolioBalance>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_balance()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /portfolio/summary/total_resting_order_value
///
/// Returns the total resting order value.
pub async fn get_resting_order_value(
    State(state): State<AppState>,
) -> Result<Json<RestingOrderValueResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_resting_order_value()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// ORDER HANDLERS
// =============================================================================

/// Handler for GET /portfolio/orders
///
/// Returns a list of orders.
pub async fn get_orders(
    State(state): State<AppState>,
    Query(params): Query<GetOrdersParams>,
) -> Result<Json<OrdersResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_orders(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /portfolio/orders/{order_id}
///
/// Returns a single order.
pub async fn get_order(
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> Result<Json<OrderResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_order(&order_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for POST /portfolio/orders
///
/// Creates a new order.
pub async fn create_order(
    State(state): State<AppState>,
    Json(request): Json<CreateOrderRequest>,
) -> Result<Json<CreateOrderResponse>, (StatusCode, String)> {
    state.logger.debug(&format!(
        "POST /portfolio/orders | ticker: {} | side: {} | action: {} | count: {:?} | yes_price: {:?} | no_price: {:?}",
        request.ticker,
        request.side,
        request.action,
        request.count,
        request.yes_price,
        request.no_price
    ));

    let result = state
        .kalshi_client
        .portfolio()
        .create_order(request)
        .await;

    match &result {
        Ok(response) => {
            state.logger.debug(&format!(
                "POST /portfolio/orders SUCCESS | order_id: {} | status: {:?} | fill_count: {}",
                response.order.order_id,
                response.order.status,
                response.order.fill_count
            ));
        }
        Err(e) => {
            state.logger.debug(&format!(
                "POST /portfolio/orders FAILED | error: {}",
                e
            ));
        }
    }

    result
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for DELETE /portfolio/orders/{order_id}
///
/// Cancels an order.
pub async fn cancel_order(
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> Result<Json<CancelOrderResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .cancel_order(&order_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for POST /portfolio/orders/batched
///
/// Batch creates multiple orders.
pub async fn batch_create_orders(
    State(state): State<AppState>,
    Json(request): Json<BatchCreateOrdersRequest>,
) -> Result<Json<BatchCreateOrdersResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .batch_create_orders(request)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for DELETE /portfolio/orders/batched
///
/// Batch cancels multiple orders.
pub async fn batch_cancel_orders(
    State(state): State<AppState>,
    Json(request): Json<BatchCancelOrdersRequest>,
) -> Result<Json<BatchCancelOrdersResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .batch_cancel_orders(request)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for POST /portfolio/orders/{order_id}/amend
///
/// Amends an existing order.
pub async fn amend_order(
    State(state): State<AppState>,
    Path(order_id): Path<String>,
    Json(request): Json<AmendOrderRequest>,
) -> Result<Json<AmendOrderResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .amend_order(&order_id, request)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for POST /portfolio/orders/{order_id}/decrease
///
/// Decreases an order size.
pub async fn decrease_order(
    State(state): State<AppState>,
    Path(order_id): Path<String>,
    Json(request): Json<DecreaseOrderRequest>,
) -> Result<Json<DecreaseOrderResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .decrease_order(&order_id, request)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /portfolio/orders/queue_positions
///
/// Returns queue positions for orders.
pub async fn get_queue_positions(
    State(state): State<AppState>,
    Query(params): Query<GetQueuePositionsParams>,
) -> Result<Json<QueuePositionsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_queue_positions(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /portfolio/orders/{order_id}/queue_position
///
/// Returns queue position for a single order.
pub async fn get_order_queue_position(
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> Result<Json<QueuePositionResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_order_queue_position(&order_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// ORDER GROUP HANDLERS
// =============================================================================

/// Handler for GET /portfolio/order_groups
///
/// Returns a list of order groups.
pub async fn get_order_groups(
    State(state): State<AppState>,
) -> Result<Json<OrderGroupsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_order_groups()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /portfolio/order_groups/{order_group_id}
///
/// Returns a single order group.
pub async fn get_order_group(
    State(state): State<AppState>,
    Path(order_group_id): Path<String>,
) -> Result<Json<OrderGroupResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_order_group(&order_group_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for POST /portfolio/order_groups/create
///
/// Creates an order group.
pub async fn create_order_group(
    State(state): State<AppState>,
    Json(request): Json<CreateOrderGroupRequest>,
) -> Result<Json<CreateOrderGroupResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .create_order_group(request)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for DELETE /portfolio/order_groups/{order_group_id}
///
/// Deletes an order group.
pub async fn delete_order_group(
    State(state): State<AppState>,
    Path(order_group_id): Path<String>,
) -> Result<StatusCode, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .delete_order_group(&order_group_id)
        .await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for PUT /portfolio/order_groups/{order_group_id}/reset
///
/// Resets an order group.
pub async fn reset_order_group(
    State(state): State<AppState>,
    Path(order_group_id): Path<String>,
) -> Result<StatusCode, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .reset_order_group(&order_group_id)
        .await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// POSITION HANDLERS
// =============================================================================

/// Handler for GET /portfolio/positions
///
/// Returns positions.
pub async fn get_positions(
    State(state): State<AppState>,
    Query(params): Query<GetPositionsParams>,
) -> Result<Json<PositionsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_positions(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// SETTLEMENT HANDLERS
// =============================================================================

/// Handler for GET /portfolio/settlements
///
/// Returns settlement history.
pub async fn get_settlements(
    State(state): State<AppState>,
    Query(params): Query<GetSettlementsParams>,
) -> Result<Json<SettlementsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_settlements(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// FILL HANDLERS
// =============================================================================

/// Handler for GET /portfolio/fills
///
/// Returns fill history.
pub async fn get_fills(
    State(state): State<AppState>,
    Query(params): Query<GetFillsParams>,
) -> Result<Json<FillsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_fills(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// SUBACCOUNT HANDLERS
// =============================================================================

/// Handler for GET /portfolio/subaccounts
///
/// Returns subaccount count.
pub async fn get_subaccounts(
    State(state): State<AppState>,
) -> Result<Json<SubaccountsResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_subaccounts()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for POST /portfolio/subaccounts
///
/// Creates a new subaccount.
pub async fn create_subaccount(
    State(state): State<AppState>,
) -> Result<Json<CreateSubaccountResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .create_subaccount()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /portfolio/subaccounts/balances
///
/// Returns subaccount balances.
pub async fn get_subaccount_balances(
    State(state): State<AppState>,
) -> Result<Json<SubaccountBalancesResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_subaccount_balances()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for POST /portfolio/subaccounts/transfer
///
/// Creates a subaccount transfer.
pub async fn create_subaccount_transfer(
    State(state): State<AppState>,
    Json(request): Json<SubaccountTransferRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .create_subaccount_transfer(request)
        .await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for GET /portfolio/subaccounts/transfers
///
/// Returns subaccount transfer history.
pub async fn get_subaccount_transfers(
    State(state): State<AppState>,
    Query(params): Query<GetSubaccountTransfersParams>,
) -> Result<Json<SubaccountTransfersResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .portfolio()
        .get_subaccount_transfers(params)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// ROUTER
// =============================================================================

/// Creates a router for portfolio proxy endpoints.
///
/// Mounts the following routes:
/// - GET /balance - Get account balance
/// - GET /summary/total_resting_order_value - Get resting order value
/// - GET /orders - List orders
/// - POST /orders - Create order
/// - GET /orders/queue_positions - Get queue positions
/// - POST /orders/batched - Batch create orders
/// - DELETE /orders/batched - Batch cancel orders
/// - GET /orders/{order_id} - Get order
/// - DELETE /orders/{order_id} - Cancel order
/// - POST /orders/{order_id}/amend - Amend order
/// - POST /orders/{order_id}/decrease - Decrease order
/// - GET /orders/{order_id}/queue_position - Get order queue position
/// - GET /order_groups - List order groups
/// - POST /order_groups/create - Create order group
/// - GET /order_groups/{order_group_id} - Get order group
/// - DELETE /order_groups/{order_group_id} - Delete order group
/// - PUT /order_groups/{order_group_id}/reset - Reset order group
/// - GET /positions - Get positions
/// - GET /settlements - Get settlements
/// - GET /fills - Get fills
/// - GET /subaccounts - Get subaccount count
/// - POST /subaccounts - Create subaccount
/// - GET /subaccounts/balances - Get subaccount balances
/// - POST /subaccounts/transfer - Create subaccount transfer
/// - GET /subaccounts/transfers - Get subaccount transfers
pub fn router() -> Router<AppState> {
    Router::new()
        // Balance
        .route("/balance", get(get_balance))
        .route("/summary/total_resting_order_value", get(get_resting_order_value))
        .route("/orders", get(get_orders).post(create_order))
        .route("/orders/queue_positions", get(get_queue_positions))
        .route("/orders/batched", post(batch_create_orders).delete(batch_cancel_orders))
        .route("/orders/{order_id}", get(get_order).delete(cancel_order))
        .route("/orders/{order_id}/amend", post(amend_order))
        .route("/orders/{order_id}/decrease", post(decrease_order))
        .route("/orders/{order_id}/queue_position", get(get_order_queue_position))
        .route("/order_groups", get(get_order_groups))
        .route("/order_groups/create", post(create_order_group))
        .route("/order_groups/{order_group_id}", get(get_order_group).delete(delete_order_group))
        .route("/order_groups/{order_group_id}/reset",put(reset_order_group))
        .route("/positions", get(get_positions))
        .route("/settlements", get(get_settlements))
        .route("/fills", get(get_fills))
        .route("/subaccounts", get(get_subaccounts).post(create_subaccount))
        .route("/subaccounts/balances", get(get_subaccount_balances))
        .route("/subaccounts/transfer", post(create_subaccount_transfer))
        .route("/subaccounts/transfers", get(get_subaccount_transfers))
}
