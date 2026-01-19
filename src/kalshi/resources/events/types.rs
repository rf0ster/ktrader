//! Request and response types for the Events resource.

use serde::{Deserialize, Serialize};

use crate::kalshi::resources::market::Market;

// =============================================================================
// ENUMS
// =============================================================================

/// Event status.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventStatus {
    Open,
    Closed,
    Settled,
}

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// An event on Kalshi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    /// Unique identifier for this event
    pub event_ticker: String,

    /// Unique identifier for the series this event belongs to
    pub series_ticker: String,

    /// Shortened descriptive title for the event
    pub sub_title: String,

    /// Full title of the event
    pub title: String,

    /// Specifies how collateral is returned when markets settle
    pub collateral_return_type: String,

    /// If true, only one market in this event can resolve to 'yes'
    pub mutually_exclusive: bool,

    /// Event category (deprecated, use series-level category instead)
    pub category: String,

    /// Whether this event is available to trade on brokers
    #[serde(default)]
    pub available_on_brokers: bool,

    /// Additional metadata for the event
    #[serde(default)]
    pub product_metadata: serde_json::Value,

    /// The specific date this event is based on (mutually exclusive with strike_period)
    pub strike_date: Option<String>,

    /// The time period this event covers (mutually exclusive with strike_date)
    pub strike_period: Option<String>,

    /// Array of markets associated with this event (only when with_nested_markets=true)
    #[serde(default)]
    pub markets: Vec<Market>,
}

/// Milestone related to events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    /// Unique identifier for the milestone
    pub id: String,

    /// Category of the milestone
    pub category: String,

    /// Type of the milestone
    #[serde(rename = "type")]
    pub milestone_type: String,

    /// Start date of the milestone
    pub start_date: String,

    /// End date of the milestone, if any
    pub end_date: Option<String>,

    /// List of event tickers related to this milestone
    #[serde(default)]
    pub related_event_tickers: Vec<String>,

    /// Title of the milestone
    pub title: String,

    /// Notification message for the milestone
    #[serde(default)]
    pub notification_message: String,

    /// Additional details about the milestone
    #[serde(default)]
    pub details: serde_json::Value,

    /// List of event tickers directly related to the outcome of this milestone
    #[serde(default)]
    pub primary_event_tickers: Vec<String>,

    /// Last time this structured target was updated
    #[serde(default)]
    pub last_updated_ts: String,

    /// Source id of milestone if available
    pub source_id: Option<String>,
}

/// Response from GET /events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventsResponse {
    /// Array of events matching the query criteria
    pub events: Vec<Event>,

    /// Pagination cursor for the next page. Empty if there are no more results.
    #[serde(default)]
    pub cursor: String,

    /// Array of milestones related to the events (only when with_milestones=true)
    #[serde(default)]
    pub milestones: Vec<Milestone>,
}

/// Response from GET /events/{event_ticker}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventResponse {
    /// The event data
    pub event: Event,

    /// Markets in this event (deprecated, use nested markets instead)
    #[serde(default)]
    pub markets: Vec<Market>,
}

/// Response from GET /events/multivariate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultivariateEventsResponse {
    /// Array of multivariate events
    pub events: Vec<Event>,

    /// Pagination cursor
    #[serde(default)]
    pub cursor: String,
}

/// Market metadata for an event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketMetadata {
    /// The ticker of the market
    pub market_ticker: String,

    /// A path to an image that represents this market
    #[serde(default)]
    pub image_url: String,

    /// The color code for the market
    #[serde(default)]
    pub color_code: String,
}

/// Settlement source for events/series.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventSettlementSource {
    /// Name of the settlement source
    #[serde(default)]
    pub name: String,

    /// URL to the settlement source
    #[serde(default)]
    pub url: String,
}

/// Response from GET /events/{event_ticker}/metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadataResponse {
    /// A path to an image that represents this event
    #[serde(default)]
    pub image_url: String,

    /// A path to the featured market image
    pub featured_image_url: Option<String>,

    /// Metadata for the markets in this event
    #[serde(default)]
    pub market_details: Vec<MarketMetadata>,

    /// Settlement sources for this event
    #[serde(default)]
    pub settlement_sources: Vec<EventSettlementSource>,

    /// Event competition
    pub competition: Option<String>,

    /// Event scope based on the competition
    pub competition_scope: Option<String>,
}

/// A percentile point in forecast history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PercentilePoint {
    /// The percentile value (0-10000)
    pub percentile: i32,

    /// The raw numerical forecast value
    pub raw_numerical_forecast: f64,

    /// The processed numerical forecast value
    pub numerical_forecast: f64,

    /// The human-readable formatted forecast value
    #[serde(default)]
    pub formatted_forecast: String,
}

/// A forecast percentile data point.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastPercentilesPoint {
    /// The event ticker this forecast is for
    pub event_ticker: String,

    /// Unix timestamp for the inclusive end of the forecast period
    pub end_period_ts: i64,

    /// Length of the forecast period in minutes
    pub period_interval: i32,

    /// Array of forecast values at different percentiles
    #[serde(default)]
    pub percentile_points: Vec<PercentilePoint>,
}

/// Response from forecast percentiles history endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastPercentilesHistoryResponse {
    /// Array of forecast percentile data points over time
    #[serde(default)]
    pub forecast_history: Vec<ForecastPercentilesPoint>,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /events endpoint.
///
/// Use the builder pattern to construct query parameters.
///
/// # Example
///
/// ```ignore
/// let params = GetEventsParams::new()
///     .limit(50)
///     .status(EventStatus::Open);
///
/// let events = client.events().get_events(params).await?;
/// ```
#[derive(Debug, Default, Clone, Deserialize)]
pub struct GetEventsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub status: Option<EventStatus>,
    pub series_ticker: Option<String>,
    pub with_nested_markets: Option<bool>,
    pub with_milestones: Option<bool>,
    pub min_close_ts: Option<i64>,
}

impl GetEventsParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of results per page (1-200, default 200).
    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Pagination cursor from previous response.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Filter by event status.
    pub fn status(mut self, status: EventStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Filter by series ticker.
    pub fn series_ticker(mut self, series_ticker: impl Into<String>) -> Self {
        self.series_ticker = Some(series_ticker.into());
        self
    }

    /// Include nested markets in response.
    pub fn with_nested_markets(mut self, include: bool) -> Self {
        self.with_nested_markets = Some(include);
        self
    }

    /// Include related milestones in response.
    pub fn with_milestones(mut self, include: bool) -> Self {
        self.with_milestones = Some(include);
        self
    }

    /// Filter events with at least one market closing after this Unix timestamp.
    pub fn min_close_ts(mut self, ts: i64) -> Self {
        self.min_close_ts = Some(ts);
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
        if let Some(ref status) = self.status {
            let status_str = match status {
                EventStatus::Open => "open",
                EventStatus::Closed => "closed",
                EventStatus::Settled => "settled",
            };
            pairs.push(("status", status_str.to_string()));
        }
        if let Some(ref series_ticker) = self.series_ticker {
            pairs.push(("series_ticker", series_ticker.clone()));
        }
        if let Some(with_nested) = self.with_nested_markets {
            pairs.push(("with_nested_markets", with_nested.to_string()));
        }
        if let Some(with_milestones) = self.with_milestones {
            pairs.push(("with_milestones", with_milestones.to_string()));
        }
        if let Some(ts) = self.min_close_ts {
            pairs.push(("min_close_ts", ts.to_string()));
        }

        pairs
    }
}

/// Parameters for GET /events/{event_ticker} endpoint.
#[derive(Debug, Default, Clone, Deserialize)]
pub struct GetEventParams {
    pub with_nested_markets: Option<bool>,
}

impl GetEventParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Include nested markets in response.
    pub fn with_nested_markets(mut self, include: bool) -> Self {
        self.with_nested_markets = Some(include);
        self
    }
}

/// Parameters for GET /events/multivariate endpoint.
#[derive(Debug, Default, Clone, Deserialize)]
pub struct GetMultivariateEventsParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
    pub status: Option<EventStatus>,
    pub series_ticker: Option<String>,
    pub collection_ticker: Option<String>,
    pub with_nested_markets: Option<bool>,
}

impl GetMultivariateEventsParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of results per page.
    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Pagination cursor from previous response.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Filter by event status.
    pub fn status(mut self, status: EventStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Filter by series ticker.
    pub fn series_ticker(mut self, series_ticker: impl Into<String>) -> Self {
        self.series_ticker = Some(series_ticker.into());
        self
    }

    /// Filter by collection ticker.
    /// Cannot be used together with series_ticker.
    pub fn collection_ticker(mut self, collection_ticker: impl Into<String>) -> Self {
        self.collection_ticker = Some(collection_ticker.into());
        self
    }

    /// Include nested markets in response.
    pub fn with_nested_markets(mut self, include: bool) -> Self {
        self.with_nested_markets = Some(include);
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
        if let Some(ref status) = self.status {
            let status_str = match status {
                EventStatus::Open => "open",
                EventStatus::Closed => "closed",
                EventStatus::Settled => "settled",
            };
            pairs.push(("status", status_str.to_string()));
        }
        if let Some(ref series_ticker) = self.series_ticker {
            pairs.push(("series_ticker", series_ticker.clone()));
        }
        if let Some(ref collection_ticker) = self.collection_ticker {
            pairs.push(("collection_ticker", collection_ticker.clone()));
        }
        if let Some(with_nested) = self.with_nested_markets {
            pairs.push(("with_nested_markets", with_nested.to_string()));
        }

        pairs
    }
}

// =============================================================================
// CANDLESTICK TYPES
// =============================================================================

/// Period interval for candlestick data.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(try_from = "i32")]
pub enum CandlestickPeriodInterval {
    /// 1 minute interval
    OneMinute = 1,
    /// 1 hour interval (60 minutes)
    OneHour = 60,
    /// 1 day interval (1440 minutes)
    OneDay = 1440,
}

impl TryFrom<i32> for CandlestickPeriodInterval {
    type Error = String;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            1 => Ok(CandlestickPeriodInterval::OneMinute),
            60 => Ok(CandlestickPeriodInterval::OneHour),
            1440 => Ok(CandlestickPeriodInterval::OneDay),
            _ => Err(format!(
                "Invalid period_interval: {}. Valid values: 1, 60, 1440",
                value
            )),
        }
    }
}

/// Parameters for GET /series/{series_ticker}/events/{ticker}/candlesticks endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct GetEventCandlesticksParams {
    pub start_ts: i64,
    pub end_ts: i64,
    pub period_interval: CandlestickPeriodInterval,
}

impl GetEventCandlesticksParams {
    /// Create new candlestick params.
    ///
    /// # Arguments
    ///
    /// * `start_ts` - Start timestamp for the range (Unix seconds)
    /// * `end_ts` - End timestamp for the range (Unix seconds)
    /// * `period_interval` - Length of each candlestick period
    pub fn new(start_ts: i64, end_ts: i64, period_interval: CandlestickPeriodInterval) -> Self {
        Self {
            start_ts,
            end_ts,
            period_interval,
        }
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("start_ts", self.start_ts.to_string()),
            ("end_ts", self.end_ts.to_string()),
            ("period_interval", (self.period_interval as i32).to_string()),
        ]
    }
}

/// OHLC data for bid/ask prices.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BidAskDistribution {
    /// Offer price at the start of the period (in cents)
    pub open: i32,
    /// Offer price at the start of the period (in dollars)
    #[serde(default)]
    pub open_dollars: String,
    /// Lowest offer price during the period (in cents)
    pub low: i32,
    /// Lowest offer price during the period (in dollars)
    #[serde(default)]
    pub low_dollars: String,
    /// Highest offer price during the period (in cents)
    pub high: i32,
    /// Highest offer price during the period (in dollars)
    #[serde(default)]
    pub high_dollars: String,
    /// Offer price at the end of the period (in cents)
    pub close: i32,
    /// Offer price at the end of the period (in dollars)
    #[serde(default)]
    pub close_dollars: String,
}

/// OHLC data for trade prices.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceDistribution {
    /// First traded price during the period (in cents)
    pub open: Option<i32>,
    /// First traded price during the period (in dollars)
    pub open_dollars: Option<String>,
    /// Lowest traded price during the period (in cents)
    pub low: Option<i32>,
    /// Lowest traded price during the period (in dollars)
    pub low_dollars: Option<String>,
    /// Highest traded price during the period (in cents)
    pub high: Option<i32>,
    /// Highest traded price during the period (in dollars)
    pub high_dollars: Option<String>,
    /// Last traded price during the period (in cents)
    pub close: Option<i32>,
    /// Last traded price during the period (in dollars)
    pub close_dollars: Option<String>,
    /// Mean traded price during the period (in cents)
    pub mean: Option<i32>,
    /// Mean traded price during the period (in dollars)
    pub mean_dollars: Option<String>,
    /// Last traded price before the period (in cents)
    pub previous: Option<i32>,
    /// Last traded price before the period (in dollars)
    pub previous_dollars: Option<String>,
    /// Minimum close price of any market during the period (in cents)
    pub min: Option<i32>,
    /// Minimum close price of any market during the period (in dollars)
    pub min_dollars: Option<String>,
    /// Maximum close price of any market during the period (in cents)
    pub max: Option<i32>,
    /// Maximum close price of any market during the period (in dollars)
    pub max_dollars: Option<String>,
}

/// A single candlestick data point for a market.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketCandlestick {
    /// Unix timestamp for the inclusive end of the candlestick period
    pub end_period_ts: i64,
    /// OHLC data for YES buy offers
    pub yes_bid: BidAskDistribution,
    /// OHLC data for YES sell offers
    pub yes_ask: BidAskDistribution,
    /// OHLC data for trade YES contract prices
    pub price: PriceDistribution,
    /// Number of contracts bought during the period
    pub volume: i64,
    /// String representation of contracts bought during the period
    #[serde(default)]
    pub volume_fp: String,
    /// Number of contracts bought by end of the period
    pub open_interest: i64,
    /// String representation of contracts bought by end of the period
    #[serde(default)]
    pub open_interest_fp: String,
}

/// Response from GET /series/{series_ticker}/events/{ticker}/candlesticks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventCandlesticksResponse {
    /// Array of market tickers in the event
    pub market_tickers: Vec<String>,
    /// Array of market candlestick arrays, one for each market in the event
    pub market_candlesticks: Vec<Vec<MarketCandlestick>>,
    /// Adjusted end timestamp if the requested candlesticks would be larger than max
    pub adjusted_end_ts: i64,
}

// =============================================================================
// FORECAST PERCENTILE HISTORY TYPES
// =============================================================================

/// Period interval for forecast percentile history.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(try_from = "i32")]
pub enum ForecastPeriodInterval {
    /// 5-second intervals
    FiveSeconds = 0,
    /// 1 minute interval
    OneMinute = 1,
    /// 1 hour interval (60 minutes)
    OneHour = 60,
    /// 1 day interval (1440 minutes)
    OneDay = 1440,
}

impl TryFrom<i32> for ForecastPeriodInterval {
    type Error = String;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(ForecastPeriodInterval::FiveSeconds),
            1 => Ok(ForecastPeriodInterval::OneMinute),
            60 => Ok(ForecastPeriodInterval::OneHour),
            1440 => Ok(ForecastPeriodInterval::OneDay),
            _ => Err(format!(
                "Invalid period_interval: {}. Valid values: 0, 1, 60, 1440",
                value
            )),
        }
    }
}

/// Parameters for GET /series/{series_ticker}/events/{ticker}/forecast_percentile_history endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct GetForecastPercentileHistoryParams {
    pub percentiles: Vec<i32>,
    pub start_ts: i64,
    pub end_ts: i64,
    pub period_interval: ForecastPeriodInterval,
}

impl GetForecastPercentileHistoryParams {
    /// Create new forecast percentile history params.
    ///
    /// # Arguments
    ///
    /// * `percentiles` - Array of percentile values to retrieve (0-10000, max 10 values)
    /// * `start_ts` - Start timestamp for the range (Unix seconds)
    /// * `end_ts` - End timestamp for the range (Unix seconds)
    /// * `period_interval` - Length of each forecast period
    pub fn new(
        percentiles: Vec<i32>,
        start_ts: i64,
        end_ts: i64,
        period_interval: ForecastPeriodInterval,
    ) -> Self {
        Self {
            percentiles,
            start_ts,
            end_ts,
            period_interval,
        }
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("start_ts", self.start_ts.to_string()),
            ("end_ts", self.end_ts.to_string()),
            ("period_interval", (self.period_interval as i32).to_string()),
        ];

        // Add each percentile as a separate query param (explode: true in OpenAPI)
        for percentile in &self.percentiles {
            pairs.push(("percentiles", percentile.to_string()));
        }

        pairs
    }
}
