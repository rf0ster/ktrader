//! Request and response types for the Market resource.

use serde::{Deserialize, Serialize};

// =============================================================================
// ENUMS
// =============================================================================

/// Market status filter for queries.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarketStatus {
    Unopened,
    Open,
    Paused,
    Closed,
    Settled,
}

/// Market lifecycle status (returned in responses).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarketLifecycleStatus {
    Initialized,
    Inactive,
    Active,
    Closed,
    Determined,
    Disputed,
    Amended,
    Finalized,
}

/// Market type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarketType {
    Binary,
    Scalar,
}

/// Market result.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarketResult {
    Yes,
    No,
    #[serde(rename = "")]
    None,
}

impl Default for MarketResult {
    fn default() -> Self {
        MarketResult::None
    }
}

/// Strike type for market evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StrikeType {
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
    Between,
    Functional,
    Custom,
    Structured,
}

/// Multivariate event filter.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MveFilter {
    Only,
    Exclude,
}

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// Price range for orders on a market.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceRange {
    /// Starting price for this range in dollars
    pub start: String,
    /// Ending price for this range in dollars
    pub end: String,
    /// Price step/tick size for this range in dollars
    pub step: String,
}

/// Selected leg for multivariate events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MveSelectedLeg {
    pub event_ticker: Option<String>,
    pub market_ticker: Option<String>,
    pub side: Option<String>,
    pub yes_settlement_value_dollars: Option<String>,
}

/// A market on Kalshi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Market {
    /// Unique identifier for the market (ticker)
    pub ticker: String,

    /// The event ticker this market belongs to
    pub event_ticker: String,

    /// Type of market (binary or scalar)
    pub market_type: MarketType,

    /// Shortened title for the yes side of this market
    #[serde(default)]
    pub yes_sub_title: String,

    /// Shortened title for the no side of this market
    #[serde(default)]
    pub no_sub_title: String,

    /// When the market was created
    #[serde(default)]
    pub created_time: String,

    /// When the market opens for trading
    #[serde(default)]
    pub open_time: String,

    /// When the market closes for trading
    #[serde(default)]
    pub close_time: String,

    /// Latest possible time for this market to expire
    #[serde(default)]
    pub latest_expiration_time: String,

    /// The amount of time after determination that the market settles
    #[serde(default)]
    pub settlement_timer_seconds: i64,

    /// Current lifecycle status of the market
    pub status: MarketLifecycleStatus,

    /// Price for the highest YES buy offer in dollars
    #[serde(default)]
    pub yes_bid_dollars: String,

    /// Price for the lowest YES sell offer in dollars
    #[serde(default)]
    pub yes_ask_dollars: String,

    /// Price for the highest NO buy offer in dollars
    #[serde(default)]
    pub no_bid_dollars: String,

    /// Price for the lowest NO sell offer in dollars
    #[serde(default)]
    pub no_ask_dollars: String,

    /// Price for the last traded YES contract in dollars
    #[serde(default)]
    pub last_price_dollars: String,

    /// Total volume in contracts
    #[serde(default)]
    pub volume: i64,

    /// String representation of market volume in contracts
    #[serde(default)]
    pub volume_fp: String,

    /// 24h volume in contracts
    #[serde(default)]
    pub volume_24h: i64,

    /// String representation of 24h volume in contracts
    #[serde(default)]
    pub volume_24h_fp: String,

    /// Market result (yes, no, or empty)
    #[serde(default)]
    pub result: MarketResult,

    /// Whether the market can close early
    #[serde(default)]
    pub can_close_early: bool,

    /// Number of contracts bought (disconsidering netting)
    #[serde(default)]
    pub open_interest: i64,

    /// String representation of open interest
    #[serde(default)]
    pub open_interest_fp: String,

    /// Total value of a single contract at settlement in dollars
    #[serde(default)]
    pub notional_value_dollars: String,

    /// Previous day's highest YES buy offer in dollars
    #[serde(default)]
    pub previous_yes_bid_dollars: String,

    /// Previous day's lowest YES sell offer in dollars
    #[serde(default)]
    pub previous_yes_ask_dollars: String,

    /// Previous day's last traded price in dollars
    #[serde(default)]
    pub previous_price_dollars: String,

    /// Current liquidity in dollars
    #[serde(default)]
    pub liquidity_dollars: String,

    /// The value considered for settlement
    #[serde(default)]
    pub expiration_value: String,

    /// Plain language description of important market terms
    #[serde(default)]
    pub rules_primary: String,

    /// Plain language description of secondary market terms
    #[serde(default)]
    pub rules_secondary: String,

    /// Price level structure defining ranges and tick sizes
    #[serde(default)]
    pub price_level_structure: String,

    /// Valid price ranges for orders
    #[serde(default)]
    pub price_ranges: Vec<PriceRange>,

    // Optional fields

    /// Expected expiration time
    pub expected_expiration_time: Option<String>,

    /// Settlement value of YES/LONG side in cents (after determination)
    pub settlement_value: Option<i64>,

    /// Settlement value in dollars (after determination)
    pub settlement_value_dollars: Option<String>,

    /// When the market was settled
    pub settlement_ts: Option<String>,

    /// When fee waiver expires
    pub fee_waiver_expiration_time: Option<String>,

    /// Condition for early close
    pub early_close_condition: Option<String>,

    /// Strike type for market evaluation
    pub strike_type: Option<StrikeType>,

    /// Minimum expiration value for YES settlement
    pub floor_strike: Option<f64>,

    /// Maximum expiration value for YES settlement
    pub cap_strike: Option<f64>,

    /// Mapping from expiration values to settlement values
    pub functional_strike: Option<String>,

    /// Custom strike object
    pub custom_strike: Option<serde_json::Value>,

    /// Multivariate event collection ticker
    pub mve_collection_ticker: Option<String>,

    /// Selected legs for multivariate events
    pub mve_selected_legs: Option<Vec<MveSelectedLeg>>,

    /// Primary participant key
    pub primary_participant_key: Option<String>,

    /// If true, market may be removed after determination if no activity
    #[serde(default)]
    pub is_provisional: bool,

    // Deprecated fields (included for compatibility)

    #[serde(default)]
    pub title: String,

    #[serde(default)]
    pub subtitle: String,

    #[serde(default)]
    pub expiration_time: String,

    #[serde(default)]
    pub response_price_units: String,

    #[serde(default)]
    pub yes_bid: f64,

    #[serde(default)]
    pub yes_ask: f64,

    #[serde(default)]
    pub no_bid: f64,

    #[serde(default)]
    pub no_ask: f64,

    #[serde(default)]
    pub last_price: f64,

    #[serde(default)]
    pub notional_value: i64,

    #[serde(default)]
    pub previous_yes_bid: i64,

    #[serde(default)]
    pub previous_yes_ask: i64,

    #[serde(default)]
    pub previous_price: i64,

    #[serde(default)]
    pub liquidity: i64,

    #[serde(default)]
    pub tick_size: i64,
}

/// Response from GET /markets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketsResponse {
    pub markets: Vec<Market>,
    pub cursor: Option<String>,
}

/// Response from GET /markets/{ticker}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketResponse {
    pub market: Market,
}

// =============================================================================
// ORDERBOOK TYPES
// =============================================================================

/// Orderbook level represented as [price, count].
pub type OrderbookLevel = Vec<f64>;

/// Price level in dollars represented as [dollars_string, count].
pub type PriceLevelDollars = Vec<serde_json::Value>;

/// Price level in dollars with fixed-point count [dollars_string, count_fp].
pub type PriceLevelDollarsCountFp = Vec<String>;

/// Legacy orderbook with integer counts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Orderbook {
    /// YES side price levels [price, count]
    #[serde(rename = "yes", default)]
    pub yes_levels: Vec<OrderbookLevel>,

    /// NO side price levels [price, count]
    #[serde(rename = "no", default)]
    pub no_levels: Vec<OrderbookLevel>,

    /// YES side price levels in dollars
    #[serde(default)]
    pub yes_dollars: Vec<PriceLevelDollars>,

    /// NO side price levels in dollars
    #[serde(default)]
    pub no_dollars: Vec<PriceLevelDollars>,
}

/// Orderbook with fixed-point contract counts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderbookCountFp {
    /// YES side price levels in dollars with fp counts
    #[serde(default)]
    pub yes_dollars: Vec<PriceLevelDollarsCountFp>,

    /// NO side price levels in dollars with fp counts
    #[serde(default)]
    pub no_dollars: Vec<PriceLevelDollarsCountFp>,
}

/// Response from GET /markets/{ticker}/orderbook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderbookResponse {
    /// Legacy integer-count orderbook
    pub orderbook: Orderbook,

    /// Orderbook with fixed-point contract counts
    pub orderbook_fp: OrderbookCountFp,
}

// =============================================================================
// CANDLESTICK TYPES
// =============================================================================

/// OHLC distribution for bid/ask prices.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BidAskDistribution {
    /// Offer price at the start of the period (in cents)
    pub open: i64,

    /// Offer price at the start of the period (in dollars)
    pub open_dollars: String,

    /// Lowest offer price during the period (in cents)
    pub low: i64,

    /// Lowest offer price during the period (in dollars)
    pub low_dollars: String,

    /// Highest offer price during the period (in cents)
    pub high: i64,

    /// Highest offer price during the period (in dollars)
    pub high_dollars: String,

    /// Offer price at the end of the period (in cents)
    pub close: i64,

    /// Offer price at the end of the period (in dollars)
    pub close_dollars: String,
}

/// OHLC distribution for trade prices.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceDistribution {
    /// First traded YES contract price during the period (in cents)
    pub open: Option<i64>,

    /// First traded YES contract price during the period (in dollars)
    pub open_dollars: Option<String>,

    /// Lowest traded YES contract price during the period (in cents)
    pub low: Option<i64>,

    /// Lowest traded YES contract price during the period (in dollars)
    pub low_dollars: Option<String>,

    /// Highest traded YES contract price during the period (in cents)
    pub high: Option<i64>,

    /// Highest traded YES contract price during the period (in dollars)
    pub high_dollars: Option<String>,

    /// Last traded YES contract price during the period (in cents)
    pub close: Option<i64>,

    /// Last traded YES contract price during the period (in dollars)
    pub close_dollars: Option<String>,

    /// Mean traded YES contract price during the period (in cents)
    pub mean: Option<i64>,

    /// Mean traded YES contract price during the period (in dollars)
    pub mean_dollars: Option<String>,

    /// Last traded YES contract price before the period (in cents)
    pub previous: Option<i64>,

    /// Last traded YES contract price before the period (in dollars)
    pub previous_dollars: Option<String>,

    /// Minimum close price during the period (in cents)
    pub min: Option<i64>,

    /// Minimum close price during the period (in dollars)
    pub min_dollars: Option<String>,

    /// Maximum close price during the period (in cents)
    pub max: Option<i64>,

    /// Maximum close price during the period (in dollars)
    pub max_dollars: Option<String>,
}

/// A market candlestick data point.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketCandlestick {
    /// Unix timestamp for the inclusive end of the candlestick period
    pub end_period_ts: i64,

    /// OHLC data for YES buy offers
    pub yes_bid: BidAskDistribution,

    /// OHLC data for YES sell offers
    pub yes_ask: BidAskDistribution,

    /// OHLC and more data for trade YES contract prices
    pub price: PriceDistribution,

    /// Number of contracts bought during the period
    pub volume: i64,

    /// String representation of contracts bought during the period
    pub volume_fp: String,

    /// Number of contracts bought by end of the period
    pub open_interest: i64,

    /// String representation of contracts bought by end of the period
    pub open_interest_fp: String,
}

/// Candlestick data for a single market.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketCandlesticksResponse {
    /// Market ticker
    pub market_ticker: String,

    /// Array of candlestick data points for the market
    pub candlesticks: Vec<MarketCandlestick>,
}

/// Response from GET /markets/candlesticks (batch endpoint)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchGetMarketCandlesticksResponse {
    /// Array of market candlestick data, one entry per requested market
    pub markets: Vec<MarketCandlesticksResponse>,
}

// =============================================================================
// TRADE TYPES
// =============================================================================

/// Taker side of a trade.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TakerSide {
    Yes,
    No,
}

/// A trade on a market.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    /// Unique identifier for this trade
    pub trade_id: String,

    /// Market ticker
    pub ticker: String,

    /// Number of contracts traded
    pub count: i64,

    /// Number of contracts as fixed-point string
    pub count_fp: String,

    /// YES price for this trade in cents
    pub yes_price: i64,

    /// NO price for this trade in cents
    pub no_price: i64,

    /// YES price in dollars
    pub yes_price_dollars: String,

    /// NO price in dollars
    pub no_price_dollars: String,

    /// Side for the taker of this trade
    pub taker_side: TakerSide,

    /// When this trade was executed
    pub created_time: Option<String>,

    /// Trade price (deprecated)
    #[serde(default)]
    pub price: f64,
}

/// Response from GET /markets/trades
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradesResponse {
    /// List of trades
    pub trades: Vec<Trade>,

    /// Cursor for pagination
    #[serde(default)]
    pub cursor: String,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /markets endpoint.
///
/// Use the builder pattern to construct query parameters.
///
/// # Example
///
/// ```ignore
/// let params = GetMarketsParams::new()
///     .limit(50)
///     .status(MarketStatus::Open)
///     .event_ticker("PRES-2024");
///
/// let markets = client.market().list(params).await?;
/// ```
#[derive(Debug, Default, Clone)]
pub struct GetMarketsParams {
    pub(crate) limit: Option<i64>,
    pub(crate) cursor: Option<String>,
    pub(crate) event_ticker: Option<String>,
    pub(crate) series_ticker: Option<String>,
    pub(crate) min_created_ts: Option<i64>,
    pub(crate) max_created_ts: Option<i64>,
    pub(crate) min_close_ts: Option<i64>,
    pub(crate) max_close_ts: Option<i64>,
    pub(crate) min_settled_ts: Option<i64>,
    pub(crate) max_settled_ts: Option<i64>,
    pub(crate) status: Option<MarketStatus>,
    pub(crate) tickers: Option<String>,
    pub(crate) mve_filter: Option<MveFilter>,
}

impl GetMarketsParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of results per page (1-1000, default 100).
    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Pagination cursor from previous response.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Filter by event ticker(s). Multiple can be comma-separated (max 10).
    pub fn event_ticker(mut self, event_ticker: impl Into<String>) -> Self {
        self.event_ticker = Some(event_ticker.into());
        self
    }

    /// Filter by series ticker.
    pub fn series_ticker(mut self, series_ticker: impl Into<String>) -> Self {
        self.series_ticker = Some(series_ticker.into());
        self
    }

    /// Filter items created after this Unix timestamp.
    pub fn min_created_ts(mut self, ts: i64) -> Self {
        self.min_created_ts = Some(ts);
        self
    }

    /// Filter items created before this Unix timestamp.
    pub fn max_created_ts(mut self, ts: i64) -> Self {
        self.max_created_ts = Some(ts);
        self
    }

    /// Filter items that close after this Unix timestamp.
    pub fn min_close_ts(mut self, ts: i64) -> Self {
        self.min_close_ts = Some(ts);
        self
    }

    /// Filter items that close before this Unix timestamp.
    pub fn max_close_ts(mut self, ts: i64) -> Self {
        self.max_close_ts = Some(ts);
        self
    }

    /// Filter items settled after this Unix timestamp.
    pub fn min_settled_ts(mut self, ts: i64) -> Self {
        self.min_settled_ts = Some(ts);
        self
    }

    /// Filter items settled before this Unix timestamp.
    pub fn max_settled_ts(mut self, ts: i64) -> Self {
        self.max_settled_ts = Some(ts);
        self
    }

    /// Filter by market status.
    pub fn status(mut self, status: MarketStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Filter by specific market tickers (comma-separated).
    pub fn tickers(mut self, tickers: impl Into<String>) -> Self {
        self.tickers = Some(tickers.into());
        self
    }

    /// Filter by multivariate events.
    pub fn mve_filter(mut self, filter: MveFilter) -> Self {
        self.mve_filter = Some(filter);
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        if let Some(limit) = self.limit {
            pairs.push(("limit", limit.to_string()));
        }
        if let Some(ref cursor) = self.cursor {
            pairs.push(("cursor", cursor.clone()));
        }
        if let Some(ref event_ticker) = self.event_ticker {
            pairs.push(("event_ticker", event_ticker.clone()));
        }
        if let Some(ref series_ticker) = self.series_ticker {
            pairs.push(("series_ticker", series_ticker.clone()));
        }
        if let Some(ts) = self.min_created_ts {
            pairs.push(("min_created_ts", ts.to_string()));
        }
        if let Some(ts) = self.max_created_ts {
            pairs.push(("max_created_ts", ts.to_string()));
        }
        if let Some(ts) = self.min_close_ts {
            pairs.push(("min_close_ts", ts.to_string()));
        }
        if let Some(ts) = self.max_close_ts {
            pairs.push(("max_close_ts", ts.to_string()));
        }
        if let Some(ts) = self.min_settled_ts {
            pairs.push(("min_settled_ts", ts.to_string()));
        }
        if let Some(ts) = self.max_settled_ts {
            pairs.push(("max_settled_ts", ts.to_string()));
        }
        if let Some(status) = self.status {
            let status_str = match status {
                MarketStatus::Unopened => "unopened",
                MarketStatus::Open => "open",
                MarketStatus::Paused => "paused",
                MarketStatus::Closed => "closed",
                MarketStatus::Settled => "settled",
            };
            pairs.push(("status", status_str.to_string()));
        }
        if let Some(ref tickers) = self.tickers {
            pairs.push(("tickers", tickers.clone()));
        }
        if let Some(mve_filter) = self.mve_filter {
            let filter_str = match mve_filter {
                MveFilter::Only => "only",
                MveFilter::Exclude => "exclude",
            };
            pairs.push(("mve_filter", filter_str.to_string()));
        }

        pairs
    }
}

/// Parameters for GET /markets/candlesticks endpoint (batch).
///
/// All parameters except `include_latest_before_start` are required.
///
/// # Example
///
/// ```ignore
/// let params = BatchGetCandlesticksParams::new(
///     "INXD-24JAN01-T3500,INXD-24JAN01-T3600",
///     1704067200,
///     1704153600,
///     60, // 60 minutes = 1 hour
/// );
///
/// let candlesticks = client.market().batch_get_candlesticks(params).await?;
/// ```
#[derive(Debug, Clone)]
pub struct BatchGetCandlesticksParams {
    /// Comma-separated list of market tickers (maximum 100)
    pub(crate) market_tickers: String,
    /// Start timestamp in Unix seconds
    pub(crate) start_ts: i64,
    /// End timestamp in Unix seconds
    pub(crate) end_ts: i64,
    /// Candlestick period interval in minutes
    pub(crate) period_interval: i32,
    /// If true, prepends the latest candlestick available before start_ts
    pub(crate) include_latest_before_start: Option<bool>,
}

impl BatchGetCandlesticksParams {
    /// Create a new params builder with all required parameters.
    ///
    /// # Arguments
    ///
    /// * `market_tickers` - Comma-separated list of market tickers (max 100)
    /// * `start_ts` - Start timestamp in Unix seconds
    /// * `end_ts` - End timestamp in Unix seconds
    /// * `period_interval` - Candlestick period interval in minutes
    pub fn new(
        market_tickers: impl Into<String>,
        start_ts: i64,
        end_ts: i64,
        period_interval: i32,
    ) -> Self {
        Self {
            market_tickers: market_tickers.into(),
            start_ts,
            end_ts,
            period_interval,
            include_latest_before_start: None,
        }
    }

    /// If true, prepends the latest candlestick available before start_ts.
    ///
    /// This synthetic candlestick is created by finding the most recent real
    /// candlestick before start_ts and projecting it forward.
    pub fn include_latest_before_start(mut self, include: bool) -> Self {
        self.include_latest_before_start = Some(include);
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        pairs.push(("market_tickers", self.market_tickers.clone()));
        pairs.push(("start_ts", self.start_ts.to_string()));
        pairs.push(("end_ts", self.end_ts.to_string()));
        pairs.push(("period_interval", self.period_interval.to_string()));

        if let Some(include) = self.include_latest_before_start {
            pairs.push(("include_latest_before_start", include.to_string()));
        }

        pairs
    }
}

/// Parameters for GET /markets/trades endpoint.
///
/// # Example
///
/// ```ignore
/// let params = GetTradesParams::new()
///     .ticker("INXD-24JAN01-T3500")
///     .limit(100);
///
/// let trades = client.market().get_trades(params).await?;
/// ```
#[derive(Debug, Default, Clone)]
pub struct GetTradesParams {
    pub(crate) ticker: Option<String>,
    pub(crate) limit: Option<i64>,
    pub(crate) cursor: Option<String>,
    pub(crate) min_ts: Option<i64>,
    pub(crate) max_ts: Option<i64>,
}

impl GetTradesParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by market ticker.
    pub fn ticker(mut self, ticker: impl Into<String>) -> Self {
        self.ticker = Some(ticker.into());
        self
    }

    /// Set the number of results per page (max 1000).
    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Pagination cursor from previous response.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Filter trades after this Unix timestamp.
    pub fn min_ts(mut self, ts: i64) -> Self {
        self.min_ts = Some(ts);
        self
    }

    /// Filter trades before this Unix timestamp.
    pub fn max_ts(mut self, ts: i64) -> Self {
        self.max_ts = Some(ts);
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        if let Some(ref ticker) = self.ticker {
            pairs.push(("ticker", ticker.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit", limit.to_string()));
        }
        if let Some(ref cursor) = self.cursor {
            pairs.push(("cursor", cursor.clone()));
        }
        if let Some(ts) = self.min_ts {
            pairs.push(("min_ts", ts.to_string()));
        }
        if let Some(ts) = self.max_ts {
            pairs.push(("max_ts", ts.to_string()));
        }

        pairs
    }
}

/// Parameters for GET /markets/{ticker}/orderbook endpoint.
#[derive(Debug, Default, Clone)]
pub struct GetOrderbookParams {
    pub(crate) depth: Option<i64>,
}

impl GetOrderbookParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the orderbook depth (number of levels per side).
    pub fn depth(mut self, depth: i64) -> Self {
        self.depth = Some(depth);
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        if let Some(depth) = self.depth {
            pairs.push(("depth", depth.to_string()));
        }

        pairs
    }
}
