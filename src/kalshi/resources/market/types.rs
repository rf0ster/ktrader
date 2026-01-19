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
