//! Request and response types for the Multivariate Event Collections resource.

use serde::{Deserialize, Serialize};

use crate::kalshi::resources::market::Market;

// =============================================================================
// ENUMS
// =============================================================================

/// Status for multivariate event collections.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectionStatus {
    Unopened,
    Open,
    Closed,
}

/// Side for ticker pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TickerSide {
    Yes,
    No,
}

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// An associated event in a multivariate collection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssociatedEvent {
    /// The event ticker
    pub ticker: String,

    /// Whether only the 'yes' side can be used for this event
    pub is_yes_only: bool,

    /// List of active quoters for this event
    #[serde(default)]
    pub active_quoters: Vec<String>,

    /// Maximum number of markets from this event (inclusive). Null means no limit.
    #[serde(default)]
    pub size_max: Option<i32>,

    /// Minimum number of markets from this event (inclusive). Null means no limit.
    #[serde(default)]
    pub size_min: Option<i32>,
}

/// A multivariate event collection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultivariateEventCollection {
    /// Unique identifier for the collection
    pub collection_ticker: String,

    /// Series associated with the collection
    pub series_ticker: String,

    /// Title of the collection
    pub title: String,

    /// Short description of the collection
    pub description: String,

    /// Open date of the collection
    pub open_date: String,

    /// Close date of the collection
    pub close_date: String,

    /// List of events with their individual configuration
    #[serde(default)]
    pub associated_events: Vec<AssociatedEvent>,

    /// List of event tickers associated with the collection (deprecated)
    #[serde(default)]
    pub associated_event_tickers: Vec<String>,

    /// Whether the collection is ordered
    pub is_ordered: bool,

    /// Whether single market per event (deprecated)
    pub is_single_market_per_event: bool,

    /// Whether all yes (deprecated)
    pub is_all_yes: bool,

    /// Minimum number of markets for lookup/create
    pub size_min: i32,

    /// Maximum number of markets for lookup/create
    pub size_max: i32,

    /// Functional description
    pub functional_description: String,
}

/// Response from GET /multivariate_event_collections/{collection_ticker}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultivariateEventCollectionResponse {
    /// The multivariate event collection
    pub multivariate_contract: MultivariateEventCollection,
}

/// Response from GET /multivariate_event_collections
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultivariateEventCollectionsResponse {
    /// List of multivariate event collections
    pub multivariate_contracts: Vec<MultivariateEventCollection>,

    /// Cursor for pagination
    #[serde(default)]
    pub cursor: Option<String>,
}

/// A ticker pair for market lookup/creation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickerPair {
    /// Market ticker identifier
    pub market_ticker: String,

    /// Event ticker identifier
    pub event_ticker: String,

    /// Side of the market (yes or no)
    pub side: String,
}

impl TickerPair {
    /// Creates a new ticker pair.
    pub fn new(market_ticker: impl Into<String>, event_ticker: impl Into<String>, side: TickerSide) -> Self {
        Self {
            market_ticker: market_ticker.into(),
            event_ticker: event_ticker.into(),
            side: match side {
                TickerSide::Yes => "yes".to_string(),
                TickerSide::No => "no".to_string(),
            },
        }
    }
}

/// Response from PUT /multivariate_event_collections/{collection_ticker}/lookup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LookupTickersResponse {
    /// Event ticker
    pub event_ticker: String,

    /// Market ticker
    pub market_ticker: String,
}

/// Response from POST /multivariate_event_collections/{collection_ticker}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMarketInCollectionResponse {
    /// Event ticker for the created market
    pub event_ticker: String,

    /// Market ticker for the created market
    pub market_ticker: String,

    /// Market payload of the created market (if with_market_payload was true)
    #[serde(default)]
    pub market: Option<Market>,
}

/// A lookup point in the collection history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LookupPoint {
    /// Event ticker for the lookup point
    pub event_ticker: String,

    /// Market ticker for the lookup point
    pub market_ticker: String,

    /// Markets that were selected for this lookup
    #[serde(default)]
    pub selected_markets: Vec<TickerPair>,

    /// Timestamp when this lookup was last queried
    pub last_queried_ts: String,
}

/// Response from GET /multivariate_event_collections/{collection_ticker}/lookup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LookupHistoryResponse {
    /// List of recent lookup points in the collection
    #[serde(default)]
    pub lookup_points: Vec<LookupPoint>,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /multivariate_event_collections endpoint.
#[derive(Debug, Default, Clone)]
pub struct GetMultivariateCollectionsParams {
    pub(crate) status: Option<String>,
    pub(crate) associated_event_ticker: Option<String>,
    pub(crate) series_ticker: Option<String>,
    pub(crate) limit: Option<i32>,
    pub(crate) cursor: Option<String>,
}

impl GetMultivariateCollectionsParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by status.
    pub fn status(mut self, status: CollectionStatus) -> Self {
        self.status = Some(match status {
            CollectionStatus::Unopened => "unopened".to_string(),
            CollectionStatus::Open => "open".to_string(),
            CollectionStatus::Closed => "closed".to_string(),
        });
        self
    }

    /// Filter by associated event ticker.
    pub fn associated_event_ticker(mut self, ticker: impl Into<String>) -> Self {
        self.associated_event_ticker = Some(ticker.into());
        self
    }

    /// Filter by series ticker.
    pub fn series_ticker(mut self, ticker: impl Into<String>) -> Self {
        self.series_ticker = Some(ticker.into());
        self
    }

    /// Set max number of results (1-200).
    pub fn limit(mut self, limit: i32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set pagination cursor.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        if let Some(ref status) = self.status {
            pairs.push(("status", status.clone()));
        }
        if let Some(ref ticker) = self.associated_event_ticker {
            pairs.push(("associated_event_ticker", ticker.clone()));
        }
        if let Some(ref ticker) = self.series_ticker {
            pairs.push(("series_ticker", ticker.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit", limit.to_string()));
        }
        if let Some(ref cursor) = self.cursor {
            pairs.push(("cursor", cursor.clone()));
        }

        pairs
    }
}

/// Request to lookup tickers for a market in a collection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LookupTickersRequest {
    /// List of selected markets
    pub selected_markets: Vec<TickerPair>,
}

impl LookupTickersRequest {
    /// Creates a new lookup request.
    pub fn new(selected_markets: Vec<TickerPair>) -> Self {
        Self { selected_markets }
    }
}

/// Request to create a market in a collection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMarketInCollectionRequest {
    /// List of selected markets
    pub selected_markets: Vec<TickerPair>,

    /// Whether to include the market payload in the response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_market_payload: Option<bool>,
}

impl CreateMarketInCollectionRequest {
    /// Creates a new request.
    pub fn new(selected_markets: Vec<TickerPair>) -> Self {
        Self {
            selected_markets,
            with_market_payload: None,
        }
    }

    /// Set whether to include the market payload in the response.
    pub fn with_market_payload(mut self, include: bool) -> Self {
        self.with_market_payload = Some(include);
        self
    }
}
