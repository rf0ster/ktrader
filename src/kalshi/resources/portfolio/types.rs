//! Request and response types for the Portfolio resource.

use serde::{Deserialize, Serialize};

// =============================================================================
// ENUMS
// =============================================================================

/// Order status.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Resting,
    Canceled,
    Executed,
    Pending,
}

/// Order side (yes or no).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderSide {
    Yes,
    No,
}

/// Order action (buy or sell).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderAction {
    Buy,
    Sell,
}

/// Order type (limit or market).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderType {
    Limit,
    Market,
}

/// Self-trade prevention type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelfTradePreventionType {
    TakerAtCross,
    Maker,
}

/// Settlement result type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettlementResult {
    Yes,
    No,
    Scalar,
    Void,
}

// =============================================================================
// BALANCE TYPES
// =============================================================================

/// Response from GET /portfolio/balance
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PortfolioBalance {
    /// Member's available balance in cents.
    pub balance: i64,

    /// Member's portfolio value in cents.
    pub portfolio_value: i64,

    /// Unix timestamp of the last update to the balance.
    pub updated_ts: i64,
}

/// Response from GET /portfolio/summary/total_resting_order_value
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestingOrderValueResponse {
    /// Total value of resting orders in cents
    pub total_resting_order_value: i64,
}

// =============================================================================
// ORDER TYPES
// =============================================================================

/// An order on Kalshi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    /// Unique order identifier
    pub order_id: String,

    /// User identifier
    #[serde(default)]
    pub user_id: String,

    /// Client-provided order ID
    #[serde(default)]
    pub client_order_id: String,

    /// Market ticker
    pub ticker: String,

    /// Order side (yes or no)
    pub side: OrderSide,

    /// Order action (buy or sell)
    pub action: OrderAction,

    /// Order type (limit or market)
    #[serde(rename = "type")]
    pub order_type: OrderType,

    /// Order status
    pub status: OrderStatus,

    /// Yes price in cents
    pub yes_price: i64,

    /// No price in cents
    pub no_price: i64,

    /// Yes price in dollars
    #[serde(default)]
    pub yes_price_dollars: String,

    /// No price in dollars
    #[serde(default)]
    pub no_price_dollars: String,

    /// Number of contracts filled
    pub fill_count: i64,

    /// Fill count as fixed-point string
    #[serde(default)]
    pub fill_count_fp: String,

    /// Remaining contracts
    pub remaining_count: i64,

    /// Remaining count as fixed-point string
    #[serde(default)]
    pub remaining_count_fp: String,

    /// Initial order size
    pub initial_count: i64,

    /// Initial count as fixed-point string
    #[serde(default)]
    pub initial_count_fp: String,

    /// Taker fees in cents
    #[serde(default)]
    pub taker_fees: i64,

    /// Maker fees in cents
    #[serde(default)]
    pub maker_fees: i64,

    /// Taker fill cost in cents
    #[serde(default)]
    pub taker_fill_cost: i64,

    /// Maker fill cost in cents
    #[serde(default)]
    pub maker_fill_cost: i64,

    /// Taker fill cost in dollars
    #[serde(default)]
    pub taker_fill_cost_dollars: String,

    /// Maker fill cost in dollars
    #[serde(default)]
    pub maker_fill_cost_dollars: String,

    /// Queue position (deprecated, always 0)
    #[serde(default)]
    pub queue_position: i64,

    /// Taker fees in dollars
    pub taker_fees_dollars: Option<String>,

    /// Maker fees in dollars
    pub maker_fees_dollars: Option<String>,

    /// Expiration time
    pub expiration_time: Option<String>,

    /// Created time
    pub created_time: Option<String>,

    /// Last update time
    pub last_update_time: Option<String>,

    /// Self-trade prevention type
    pub self_trade_prevention_type: Option<SelfTradePreventionType>,

    /// Order group ID
    pub order_group_id: Option<String>,

    /// Cancel on exchange pause
    #[serde(default)]
    pub cancel_order_on_pause: bool,
}

/// Response from GET /portfolio/orders
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrdersResponse {
    /// List of orders
    pub orders: Vec<Order>,

    /// Pagination cursor
    #[serde(default)]
    pub cursor: String,
}

/// Response from GET /portfolio/orders/{order_id}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderResponse {
    /// The order
    pub order: Order,
}

/// Response from POST /portfolio/orders (create order)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderResponse {
    /// The created order
    pub order: Order,
}

/// Response from DELETE /portfolio/orders/{order_id} (cancel order)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelOrderResponse {
    /// The canceled order
    pub order: Order,

    /// Number of contracts canceled
    pub reduced_by: i64,

    /// Reduced by as fixed-point string
    #[serde(default)]
    pub reduced_by_fp: String,
}

/// API error in batch responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    /// Error code
    pub code: Option<String>,

    /// Error message
    pub message: Option<String>,
}

/// Individual response in batch create
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCreateOrderIndividualResponse {
    /// Client order ID if provided
    pub client_order_id: Option<String>,

    /// The created order (if successful)
    pub order: Option<Order>,

    /// Error (if failed)
    pub error: Option<ApiError>,
}

/// Response from POST /portfolio/orders/batched
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCreateOrdersResponse {
    /// Individual responses for each order
    pub orders: Vec<BatchCreateOrderIndividualResponse>,
}

/// Individual response in batch cancel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCancelOrderIndividualResponse {
    /// The order ID
    pub order_id: String,

    /// The order (if successful)
    pub order: Option<Order>,

    /// Number of contracts canceled
    pub reduced_by: i64,

    /// Reduced by as fixed-point string
    #[serde(default)]
    pub reduced_by_fp: String,

    /// Error (if failed)
    pub error: Option<ApiError>,
}

/// Response from DELETE /portfolio/orders/batched
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCancelOrdersResponse {
    /// Individual responses for each order
    pub orders: Vec<BatchCancelOrderIndividualResponse>,
}

/// Response from POST /portfolio/orders/{order_id}/amend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmendOrderResponse {
    /// The order before amendment
    pub old_order: Order,

    /// The order after amendment
    pub order: Order,
}

/// Response from POST /portfolio/orders/{order_id}/decrease
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecreaseOrderResponse {
    /// The updated order
    pub order: Order,
}

/// Queue position for an order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderQueuePosition {
    /// Order ID
    pub order_id: String,

    /// Market ticker
    pub market_ticker: String,

    /// Queue position
    pub queue_position: i32,
}

/// Response from GET /portfolio/orders/{order_id}/queue_position
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuePositionResponse {
    /// The queue position
    pub queue_position: i32,
}

/// Response from GET /portfolio/orders/queue_positions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuePositionsResponse {
    /// Queue positions for orders
    pub queue_positions: Vec<OrderQueuePosition>,
}

// =============================================================================
// ORDER GROUP TYPES
// =============================================================================

/// An order group.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderGroup {
    /// Unique identifier
    pub id: String,

    /// Whether auto-cancel is enabled
    pub is_auto_cancel_enabled: bool,
}

/// Response from GET /portfolio/order_groups
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderGroupsResponse {
    /// List of order groups
    #[serde(default)]
    pub order_groups: Vec<OrderGroup>,
}

/// Response from GET /portfolio/order_groups/{order_group_id}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderGroupResponse {
    /// Whether auto-cancel is enabled
    pub is_auto_cancel_enabled: bool,

    /// List of order IDs in this group
    #[serde(default)]
    pub orders: Vec<String>,
}

/// Response from POST /portfolio/order_groups/create
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderGroupResponse {
    /// The created order group ID
    pub order_group_id: String,
}

// =============================================================================
// POSITION TYPES
// =============================================================================

/// A market position.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketPosition {
    /// Market ticker
    pub ticker: String,

    /// Total spent on this market in cents
    pub total_traded: i64,

    /// Total spent in dollars
    #[serde(default)]
    pub total_traded_dollars: String,

    /// Number of contracts (negative=NO, positive=YES)
    pub position: i32,

    /// Position as fixed-point string
    #[serde(default)]
    pub position_fp: String,

    /// Cost of aggregate position in cents
    pub market_exposure: i64,

    /// Market exposure in dollars
    #[serde(default)]
    pub market_exposure_dollars: String,

    /// Realized PnL in cents
    pub realized_pnl: i64,

    /// Realized PnL in dollars
    #[serde(default)]
    pub realized_pnl_dollars: String,

    /// Aggregate size of resting orders (deprecated)
    #[serde(default)]
    pub resting_orders_count: i32,

    /// Fees paid in cents
    pub fees_paid: i64,

    /// Fees paid in dollars
    #[serde(default)]
    pub fees_paid_dollars: String,

    /// Last update time
    pub last_updated_ts: Option<String>,
}

/// An event position.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventPosition {
    /// Event ticker
    pub event_ticker: String,

    /// Total cost in cents
    pub total_cost: i64,

    /// Total cost in dollars
    #[serde(default)]
    pub total_cost_dollars: String,

    /// Total shares traded
    pub total_cost_shares: i64,

    /// Total shares as fixed-point string
    #[serde(default)]
    pub total_cost_shares_fp: String,

    /// Event exposure in cents
    pub event_exposure: i64,

    /// Event exposure in dollars
    #[serde(default)]
    pub event_exposure_dollars: String,

    /// Realized PnL in cents
    pub realized_pnl: i64,

    /// Realized PnL in dollars
    #[serde(default)]
    pub realized_pnl_dollars: String,

    /// Fees paid in cents
    pub fees_paid: i64,

    /// Fees paid in dollars
    #[serde(default)]
    pub fees_paid_dollars: String,

    /// [DEPRECATED] Aggregate size of resting orders in contract units
    #[serde(default)]
    pub resting_orders_count: i32,
}

/// Response from GET /portfolio/positions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionsResponse {
    /// Market positions
    #[serde(default)]
    pub market_positions: Vec<MarketPosition>,

    /// Event positions
    #[serde(default)]
    pub event_positions: Vec<EventPosition>,

    /// Pagination cursor
    pub cursor: Option<String>,
}

// =============================================================================
// SETTLEMENT TYPES
// =============================================================================

/// A settlement record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settlement {
    /// Market ticker
    pub ticker: String,

    /// Event ticker
    pub event_ticker: String,

    /// Settlement result
    pub market_result: SettlementResult,

    /// YES contracts at settlement
    pub yes_count: i64,

    /// YES count as fixed-point string
    #[serde(default)]
    pub yes_count_fp: String,

    /// Total cost of YES contracts in cents
    pub yes_total_cost: i64,

    /// NO contracts at settlement
    pub no_count: i64,

    /// NO count as fixed-point string
    #[serde(default)]
    pub no_count_fp: String,

    /// Total cost of NO contracts in cents
    pub no_total_cost: i64,

    /// Revenue from settlement in cents
    pub revenue: i64,

    /// Settlement timestamp
    pub settled_time: String,

    /// Fees paid as fixed-point dollars
    #[serde(default)]
    pub fee_cost: String,

    /// Payout per YES contract in cents
    pub value: Option<i64>,
}

/// Response from GET /portfolio/settlements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementsResponse {
    /// List of settlements
    pub settlements: Vec<Settlement>,

    /// Pagination cursor
    pub cursor: Option<String>,
}

// =============================================================================
// FILL TYPES
// =============================================================================

/// A fill (trade execution).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fill {
    /// Unique fill identifier
    pub fill_id: String,

    /// Trade ID (legacy, same as fill_id)
    #[serde(default)]
    pub trade_id: String,

    /// Order ID that resulted in this fill
    pub order_id: String,

    /// Client order ID
    pub client_order_id: Option<String>,

    /// Market ticker
    pub ticker: String,

    /// Market ticker (legacy, same as ticker)
    #[serde(default)]
    pub market_ticker: String,

    /// Fill side (yes or no)
    pub side: OrderSide,

    /// Fill action (buy or sell)
    pub action: OrderAction,

    /// Number of contracts
    pub count: i64,

    /// Count as fixed-point string
    #[serde(default)]
    pub count_fp: String,

    /// Fill price (deprecated)
    #[serde(default)]
    pub price: f64,

    /// YES price in cents
    pub yes_price: i64,

    /// NO price in cents
    pub no_price: i64,

    /// YES price in fixed-point dollars
    #[serde(default)]
    pub yes_price_fixed: String,

    /// NO price in fixed-point dollars
    #[serde(default)]
    pub no_price_fixed: String,

    /// Whether this was a taker fill
    pub is_taker: bool,

    /// When this fill was executed
    pub created_time: Option<String>,

    /// Unix timestamp (legacy)
    pub ts: Option<i64>,
}

/// Response from GET /portfolio/fills
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FillsResponse {
    /// List of fills
    pub fills: Vec<Fill>,

    /// Pagination cursor
    #[serde(default)]
    pub cursor: String,
}

// =============================================================================
// SUBACCOUNT TYPES
// =============================================================================

/// Subaccount balance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubaccountBalance {
    /// Subaccount number (0 = primary, 1-32 = subaccounts)
    pub subaccount_number: i32,

    /// Balance in centicents
    pub balance: i64,

    /// Last update timestamp
    pub updated_ts: i64,
}

/// Response from GET /portfolio/subaccounts/balances
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubaccountBalancesResponse {
    /// List of subaccount balances
    pub subaccount_balances: Vec<SubaccountBalance>,
}

/// Response from POST /portfolio/subaccounts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSubaccountResponse {
    /// The sequential number assigned to this subaccount (1-32)
    pub subaccount_number: i32,
}

/// Subaccount transfer record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubaccountTransfer {
    /// Unique transfer identifier
    pub transfer_id: String,

    /// Source subaccount number
    pub from_subaccount: i32,

    /// Destination subaccount number
    pub to_subaccount: i32,

    /// Transfer amount in cents
    pub amount: i64,

    /// When the transfer was created
    pub created_ts: i64,
}

/// Response from GET /portfolio/subaccounts/transfers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubaccountTransfersResponse {
    /// List of transfers
    pub transfers: Vec<SubaccountTransfer>,

    /// Pagination cursor
    pub cursor: Option<String>,
}

/// Response from GET /portfolio/subaccounts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubaccountsResponse {
    /// Number of subaccounts
    pub subaccount_count: i32,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /portfolio/orders
#[derive(Debug, Default, Clone)]
pub struct GetOrdersParams {
    pub(crate) ticker: Option<String>,
    pub(crate) event_ticker: Option<String>,
    pub(crate) min_ts: Option<i64>,
    pub(crate) max_ts: Option<i64>,
    pub(crate) status: Option<String>,
    pub(crate) limit: Option<i64>,
    pub(crate) cursor: Option<String>,
    pub(crate) subaccount: Option<i32>,
}

impl GetOrdersParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ticker(mut self, ticker: impl Into<String>) -> Self {
        self.ticker = Some(ticker.into());
        self
    }

    pub fn event_ticker(mut self, event_ticker: impl Into<String>) -> Self {
        self.event_ticker = Some(event_ticker.into());
        self
    }

    pub fn min_ts(mut self, ts: i64) -> Self {
        self.min_ts = Some(ts);
        self
    }

    pub fn max_ts(mut self, ts: i64) -> Self {
        self.max_ts = Some(ts);
        self
    }

    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn subaccount(mut self, subaccount: i32) -> Self {
        self.subaccount = Some(subaccount);
        self
    }

    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(ref v) = self.ticker {
            pairs.push(("ticker", v.clone()));
        }
        if let Some(ref v) = self.event_ticker {
            pairs.push(("event_ticker", v.clone()));
        }
        if let Some(v) = self.min_ts {
            pairs.push(("min_ts", v.to_string()));
        }
        if let Some(v) = self.max_ts {
            pairs.push(("max_ts", v.to_string()));
        }
        if let Some(ref v) = self.status {
            pairs.push(("status", v.clone()));
        }
        if let Some(v) = self.limit {
            pairs.push(("limit", v.to_string()));
        }
        if let Some(ref v) = self.cursor {
            pairs.push(("cursor", v.clone()));
        }
        if let Some(v) = self.subaccount {
            pairs.push(("subaccount", v.to_string()));
        }
        pairs
    }
}

/// Request body for creating an order.
#[derive(Debug, Clone, Serialize)]
pub struct CreateOrderRequest {
    pub ticker: String,
    pub side: String,
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count_fp: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub order_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yes_price: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_price: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yes_price_dollars: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_price_dollars: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_ts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_in_force: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_max_cost: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_only: Option<bool>,
    /// Deprecated: Use reduce_only instead. Only accepts value of 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_position_floor: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_trade_prevention_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_group_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_order_on_pause: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<i32>,
}

impl CreateOrderRequest {
    pub fn new(ticker: impl Into<String>, side: impl Into<String>, action: impl Into<String>) -> Self {
        Self {
            ticker: ticker.into(),
            side: side.into(),
            action: action.into(),
            client_order_id: None,
            count: None,
            count_fp: None,
            order_type: None,
            yes_price: None,
            no_price: None,
            yes_price_dollars: None,
            no_price_dollars: None,
            expiration_ts: None,
            time_in_force: None,
            buy_max_cost: None,
            post_only: None,
            reduce_only: None,
            sell_position_floor: None,
            self_trade_prevention_type: None,
            order_group_id: None,
            cancel_order_on_pause: None,
            subaccount: None,
        }
    }

    pub fn count(mut self, count: i64) -> Self {
        self.count = Some(count);
        self
    }

    pub fn order_type(mut self, order_type: impl Into<String>) -> Self {
        self.order_type = Some(order_type.into());
        self
    }

    pub fn yes_price(mut self, price: i64) -> Self {
        self.yes_price = Some(price);
        self
    }

    pub fn no_price(mut self, price: i64) -> Self {
        self.no_price = Some(price);
        self
    }

    pub fn yes_price_dollars(mut self, price: impl Into<String>) -> Self {
        self.yes_price_dollars = Some(price.into());
        self
    }

    pub fn client_order_id(mut self, id: impl Into<String>) -> Self {
        self.client_order_id = Some(id.into());
        self
    }

    pub fn time_in_force(mut self, tif: impl Into<String>) -> Self {
        self.time_in_force = Some(tif.into());
        self
    }

    pub fn post_only(mut self, post_only: bool) -> Self {
        self.post_only = Some(post_only);
        self
    }

    pub fn reduce_only(mut self, reduce_only: bool) -> Self {
        self.reduce_only = Some(reduce_only);
        self
    }
}

/// Request body for batch creating orders.
#[derive(Debug, Clone, Serialize)]
pub struct BatchCreateOrdersRequest {
    pub orders: Vec<CreateOrderRequest>,
}

/// Request body for batch canceling orders.
#[derive(Debug, Clone, Serialize)]
pub struct BatchCancelOrdersRequest {
    pub ids: Vec<String>,
}

/// Request body for amending an order.
#[derive(Debug, Clone, Serialize)]
pub struct AmendOrderRequest {
    pub ticker: String,
    pub side: String,
    pub action: String,
    pub client_order_id: String,
    pub updated_client_order_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yes_price: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_price: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yes_price_dollars: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_price_dollars: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count_fp: Option<String>,
}

/// Request body for decreasing an order.
#[derive(Debug, Clone, Serialize)]
pub struct DecreaseOrderRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_by: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_by_fp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_to: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_to_fp: Option<String>,
}

/// Parameters for GET /portfolio/orders/queue_positions
#[derive(Debug, Default, Clone)]
pub struct GetQueuePositionsParams {
    pub(crate) ticker: Option<String>,
    pub(crate) event_ticker: Option<String>,
}

impl GetQueuePositionsParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ticker(mut self, ticker: impl Into<String>) -> Self {
        self.ticker = Some(ticker.into());
        self
    }

    pub fn event_ticker(mut self, event_ticker: impl Into<String>) -> Self {
        self.event_ticker = Some(event_ticker.into());
        self
    }

    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(ref v) = self.ticker {
            pairs.push(("ticker", v.clone()));
        }
        if let Some(ref v) = self.event_ticker {
            pairs.push(("event_ticker", v.clone()));
        }
        pairs
    }
}

/// Request body for creating an order group.
#[derive(Debug, Clone, Serialize)]
pub struct CreateOrderGroupRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_limit_fp: Option<String>,
}

/// Parameters for GET /portfolio/positions
#[derive(Debug, Default, Clone)]
pub struct GetPositionsParams {
    pub(crate) cursor: Option<String>,
    pub(crate) limit: Option<i64>,
    pub(crate) count_filter: Option<String>,
    pub(crate) ticker: Option<String>,
    pub(crate) event_ticker: Option<String>,
    pub(crate) subaccount: Option<i32>,
}

impl GetPositionsParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn count_filter(mut self, filter: impl Into<String>) -> Self {
        self.count_filter = Some(filter.into());
        self
    }

    pub fn ticker(mut self, ticker: impl Into<String>) -> Self {
        self.ticker = Some(ticker.into());
        self
    }

    pub fn event_ticker(mut self, event_ticker: impl Into<String>) -> Self {
        self.event_ticker = Some(event_ticker.into());
        self
    }

    pub fn subaccount(mut self, subaccount: i32) -> Self {
        self.subaccount = Some(subaccount);
        self
    }

    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(ref v) = self.cursor {
            pairs.push(("cursor", v.clone()));
        }
        if let Some(v) = self.limit {
            pairs.push(("limit", v.to_string()));
        }
        if let Some(ref v) = self.count_filter {
            pairs.push(("count_filter", v.clone()));
        }
        if let Some(ref v) = self.ticker {
            pairs.push(("ticker", v.clone()));
        }
        if let Some(ref v) = self.event_ticker {
            pairs.push(("event_ticker", v.clone()));
        }
        if let Some(v) = self.subaccount {
            pairs.push(("subaccount", v.to_string()));
        }
        pairs
    }
}

/// Parameters for GET /portfolio/settlements
#[derive(Debug, Default, Clone)]
pub struct GetSettlementsParams {
    pub(crate) limit: Option<i64>,
    pub(crate) cursor: Option<String>,
    pub(crate) ticker: Option<String>,
    pub(crate) event_ticker: Option<String>,
    pub(crate) min_ts: Option<i64>,
    pub(crate) max_ts: Option<i64>,
}

impl GetSettlementsParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn ticker(mut self, ticker: impl Into<String>) -> Self {
        self.ticker = Some(ticker.into());
        self
    }

    pub fn event_ticker(mut self, event_ticker: impl Into<String>) -> Self {
        self.event_ticker = Some(event_ticker.into());
        self
    }

    pub fn min_ts(mut self, ts: i64) -> Self {
        self.min_ts = Some(ts);
        self
    }

    pub fn max_ts(mut self, ts: i64) -> Self {
        self.max_ts = Some(ts);
        self
    }

    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(v) = self.limit {
            pairs.push(("limit", v.to_string()));
        }
        if let Some(ref v) = self.cursor {
            pairs.push(("cursor", v.clone()));
        }
        if let Some(ref v) = self.ticker {
            pairs.push(("ticker", v.clone()));
        }
        if let Some(ref v) = self.event_ticker {
            pairs.push(("event_ticker", v.clone()));
        }
        if let Some(v) = self.min_ts {
            pairs.push(("min_ts", v.to_string()));
        }
        if let Some(v) = self.max_ts {
            pairs.push(("max_ts", v.to_string()));
        }
        pairs
    }
}

/// Parameters for GET /portfolio/fills
#[derive(Debug, Default, Clone)]
pub struct GetFillsParams {
    pub(crate) ticker: Option<String>,
    pub(crate) order_id: Option<String>,
    pub(crate) min_ts: Option<i64>,
    pub(crate) max_ts: Option<i64>,
    pub(crate) limit: Option<i64>,
    pub(crate) cursor: Option<String>,
    pub(crate) subaccount: Option<i32>,
}

impl GetFillsParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ticker(mut self, ticker: impl Into<String>) -> Self {
        self.ticker = Some(ticker.into());
        self
    }

    pub fn order_id(mut self, order_id: impl Into<String>) -> Self {
        self.order_id = Some(order_id.into());
        self
    }

    pub fn min_ts(mut self, ts: i64) -> Self {
        self.min_ts = Some(ts);
        self
    }

    pub fn max_ts(mut self, ts: i64) -> Self {
        self.max_ts = Some(ts);
        self
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn subaccount(mut self, subaccount: i32) -> Self {
        self.subaccount = Some(subaccount);
        self
    }

    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(ref v) = self.ticker {
            pairs.push(("ticker", v.clone()));
        }
        if let Some(ref v) = self.order_id {
            pairs.push(("order_id", v.clone()));
        }
        if let Some(v) = self.min_ts {
            pairs.push(("min_ts", v.to_string()));
        }
        if let Some(v) = self.max_ts {
            pairs.push(("max_ts", v.to_string()));
        }
        if let Some(v) = self.limit {
            pairs.push(("limit", v.to_string()));
        }
        if let Some(ref v) = self.cursor {
            pairs.push(("cursor", v.clone()));
        }
        if let Some(v) = self.subaccount {
            pairs.push(("subaccount", v.to_string()));
        }
        pairs
    }
}

/// Request body for creating a subaccount transfer.
#[derive(Debug, Clone, Serialize)]
pub struct SubaccountTransferRequest {
    pub client_transfer_id: String,
    pub from_subaccount: i32,
    pub to_subaccount: i32,
    pub amount_cents: i64,
}

/// Parameters for GET /portfolio/subaccounts/transfers
#[derive(Debug, Default, Clone)]
pub struct GetSubaccountTransfersParams {
    pub(crate) limit: Option<i64>,
    pub(crate) cursor: Option<String>,
}

impl GetSubaccountTransfersParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(v) = self.limit {
            pairs.push(("limit", v.to_string()));
        }
        if let Some(ref v) = self.cursor {
            pairs.push(("cursor", v.clone()));
        }
        pairs
    }
}
