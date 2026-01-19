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
#[derive(Debug, Default, Clone)]
pub struct GetEventsParams {
    pub(crate) limit: Option<i64>,
    pub(crate) cursor: Option<String>,
    pub(crate) status: Option<EventStatus>,
    pub(crate) series_ticker: Option<String>,
    pub(crate) with_nested_markets: Option<bool>,
    pub(crate) with_milestones: Option<bool>,
    pub(crate) min_close_ts: Option<i64>,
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
