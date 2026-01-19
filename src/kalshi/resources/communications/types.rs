//! Request and response types for the Communications resource.

use serde::{Deserialize, Serialize};

// =============================================================================
// ENUMS
// =============================================================================

/// RFQ status.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RfqStatus {
    Open,
    Closed,
}

/// Quote status.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuoteStatus {
    Open,
    Accepted,
    Confirmed,
    Executed,
    Cancelled,
}

/// Side for accepting a quote.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuoteSide {
    Yes,
    No,
}

// =============================================================================
// SHARED TYPES
// =============================================================================

/// A selected leg in an MVE (Multivariate Event) collection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MveSelectedLeg {
    /// Unique identifier for the selected event
    #[serde(default)]
    pub event_ticker: Option<String>,

    /// Unique identifier for the selected market
    #[serde(default)]
    pub market_ticker: Option<String>,
}

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// Response from GET /communications/id
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunicationsIdResponse {
    /// Public communications ID for the user
    pub communications_id: String,
}

/// An RFQ (Request for Quote).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rfq {
    /// Unique identifier for the RFQ
    pub id: String,

    /// Public communications ID of the RFQ creator
    pub creator_id: String,

    /// The ticker of the market this RFQ is for
    pub market_ticker: String,

    /// Number of contracts requested
    pub contracts: i64,

    /// String representation of contracts
    pub contracts_fp: String,

    /// Target cost in centi-cents
    #[serde(default)]
    pub target_cost_centi_cents: Option<i64>,

    /// Current status of the RFQ
    pub status: String,

    /// Timestamp when the RFQ was created
    pub created_ts: String,

    /// Ticker of the MVE collection this market belongs to
    #[serde(default)]
    pub mve_collection_ticker: Option<String>,

    /// Selected legs for the MVE collection
    #[serde(default)]
    pub mve_selected_legs: Option<Vec<MveSelectedLeg>>,

    /// Whether to rest the remainder of the RFQ after execution
    #[serde(default)]
    pub rest_remainder: Option<bool>,

    /// Reason for RFQ cancellation if cancelled
    #[serde(default)]
    pub cancellation_reason: Option<String>,

    /// User ID of the RFQ creator (private field)
    #[serde(default)]
    pub creator_user_id: Option<String>,

    /// Timestamp when the RFQ was cancelled
    #[serde(default)]
    pub cancelled_ts: Option<String>,

    /// Timestamp when the RFQ was last updated
    #[serde(default)]
    pub updated_ts: Option<String>,
}

/// Response from GET /communications/rfqs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RfqsResponse {
    /// List of RFQs
    pub rfqs: Vec<Rfq>,

    /// Cursor for pagination
    #[serde(default)]
    pub cursor: Option<String>,
}

/// Response from GET /communications/rfqs/{rfq_id}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RfqResponse {
    /// The RFQ details
    pub rfq: Rfq,
}

/// Response from POST /communications/rfqs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRfqResponse {
    /// The ID of the newly created RFQ
    pub id: String,
}

/// A Quote.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quote {
    /// Unique identifier for the quote
    pub id: String,

    /// ID of the RFQ this quote responds to
    pub rfq_id: String,

    /// Public communications ID of the quote creator
    pub creator_id: String,

    /// Public communications ID of the RFQ creator
    #[serde(default)]
    pub rfq_creator_id: Option<String>,

    /// The ticker of the market
    pub market_ticker: String,

    /// Number of contracts in the quote
    pub contracts: i64,

    /// String representation of contracts
    pub contracts_fp: String,

    /// Bid price for YES contracts in cents
    pub yes_bid: i64,

    /// Bid price for NO contracts in cents
    pub no_bid: i64,

    /// Bid price for YES contracts in dollars
    pub yes_bid_dollars: String,

    /// Bid price for NO contracts in dollars
    pub no_bid_dollars: String,

    /// Timestamp when the quote was created
    pub created_ts: String,

    /// Timestamp when the quote was last updated
    pub updated_ts: String,

    /// Current status of the quote
    pub status: String,

    /// The side that was accepted (yes or no)
    #[serde(default)]
    pub accepted_side: Option<String>,

    /// Timestamp when the quote was accepted
    #[serde(default)]
    pub accepted_ts: Option<String>,

    /// Timestamp when the quote was confirmed
    #[serde(default)]
    pub confirmed_ts: Option<String>,

    /// Timestamp when the quote was executed
    #[serde(default)]
    pub executed_ts: Option<String>,

    /// Timestamp when the quote was cancelled
    #[serde(default)]
    pub cancelled_ts: Option<String>,

    /// Whether to rest the remainder of the quote after execution
    #[serde(default)]
    pub rest_remainder: Option<bool>,

    /// Reason for quote cancellation if cancelled
    #[serde(default)]
    pub cancellation_reason: Option<String>,

    /// User ID of the quote creator (private field)
    #[serde(default)]
    pub creator_user_id: Option<String>,

    /// User ID of the RFQ creator (private field)
    #[serde(default)]
    pub rfq_creator_user_id: Option<String>,

    /// Total value requested in the RFQ in centi-cents
    #[serde(default)]
    pub rfq_target_cost_centi_cents: Option<i64>,

    /// Order ID for the RFQ creator (private field)
    #[serde(default)]
    pub rfq_creator_order_id: Option<String>,

    /// Order ID for the quote creator (private field)
    #[serde(default)]
    pub creator_order_id: Option<String>,
}

/// Response from GET /communications/quotes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotesResponse {
    /// List of quotes
    pub quotes: Vec<Quote>,

    /// Cursor for pagination
    #[serde(default)]
    pub cursor: Option<String>,
}

/// Response from GET /communications/quotes/{quote_id}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteResponse {
    /// The quote details
    pub quote: Quote,
}

/// Response from POST /communications/quotes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateQuoteResponse {
    /// The ID of the newly created quote
    pub id: String,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /communications/rfqs endpoint.
#[derive(Debug, Default, Clone)]
pub struct GetRfqsParams {
    pub(crate) cursor: Option<String>,
    pub(crate) event_ticker: Option<String>,
    pub(crate) market_ticker: Option<String>,
    pub(crate) limit: Option<i32>,
    pub(crate) status: Option<String>,
    pub(crate) creator_user_id: Option<String>,
}

impl GetRfqsParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set pagination cursor.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Filter by event ticker.
    pub fn event_ticker(mut self, ticker: impl Into<String>) -> Self {
        self.event_ticker = Some(ticker.into());
        self
    }

    /// Filter by market ticker.
    pub fn market_ticker(mut self, ticker: impl Into<String>) -> Self {
        self.market_ticker = Some(ticker.into());
        self
    }

    /// Set page size limit (1-100, default 100).
    pub fn limit(mut self, limit: i32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Filter by status.
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Filter by creator user ID.
    pub fn creator_user_id(mut self, user_id: impl Into<String>) -> Self {
        self.creator_user_id = Some(user_id.into());
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        if let Some(ref cursor) = self.cursor {
            pairs.push(("cursor", cursor.clone()));
        }
        if let Some(ref ticker) = self.event_ticker {
            pairs.push(("event_ticker", ticker.clone()));
        }
        if let Some(ref ticker) = self.market_ticker {
            pairs.push(("market_ticker", ticker.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit", limit.to_string()));
        }
        if let Some(ref status) = self.status {
            pairs.push(("status", status.clone()));
        }
        if let Some(ref user_id) = self.creator_user_id {
            pairs.push(("creator_user_id", user_id.clone()));
        }

        pairs
    }
}

/// Request to create an RFQ.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRfqRequest {
    /// The ticker of the market
    pub market_ticker: String,

    /// Whether to rest the remainder after execution
    pub rest_remainder: bool,

    /// Number of contracts (whole contracts only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts: Option<i64>,

    /// String representation of contracts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_fp: Option<String>,

    /// Target cost in centi-cents
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_cost_centi_cents: Option<i64>,

    /// Whether to replace existing RFQs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replace_existing: Option<bool>,

    /// Subtrader ID (FCM members only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtrader_id: Option<String>,
}

impl CreateRfqRequest {
    /// Creates a new RFQ request.
    pub fn new(market_ticker: impl Into<String>, rest_remainder: bool) -> Self {
        Self {
            market_ticker: market_ticker.into(),
            rest_remainder,
            contracts: None,
            contracts_fp: None,
            target_cost_centi_cents: None,
            replace_existing: None,
            subtrader_id: None,
        }
    }

    /// Sets the number of contracts.
    pub fn contracts(mut self, contracts: i64) -> Self {
        self.contracts = Some(contracts);
        self
    }

    /// Sets the target cost in centi-cents.
    pub fn target_cost_centi_cents(mut self, cost: i64) -> Self {
        self.target_cost_centi_cents = Some(cost);
        self
    }

    /// Sets whether to replace existing RFQs.
    pub fn replace_existing(mut self, replace: bool) -> Self {
        self.replace_existing = Some(replace);
        self
    }
}

/// Parameters for GET /communications/quotes endpoint.
#[derive(Debug, Default, Clone)]
pub struct GetQuotesParams {
    pub(crate) cursor: Option<String>,
    pub(crate) event_ticker: Option<String>,
    pub(crate) market_ticker: Option<String>,
    pub(crate) limit: Option<i32>,
    pub(crate) status: Option<String>,
    pub(crate) quote_creator_user_id: Option<String>,
    pub(crate) rfq_creator_user_id: Option<String>,
    pub(crate) rfq_creator_subtrader_id: Option<String>,
    pub(crate) rfq_id: Option<String>,
}

impl GetQuotesParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set pagination cursor.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Filter by event ticker.
    pub fn event_ticker(mut self, ticker: impl Into<String>) -> Self {
        self.event_ticker = Some(ticker.into());
        self
    }

    /// Filter by market ticker.
    pub fn market_ticker(mut self, ticker: impl Into<String>) -> Self {
        self.market_ticker = Some(ticker.into());
        self
    }

    /// Set page size limit (1-500, default 500).
    pub fn limit(mut self, limit: i32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Filter by status.
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Filter by quote creator user ID.
    pub fn quote_creator_user_id(mut self, user_id: impl Into<String>) -> Self {
        self.quote_creator_user_id = Some(user_id.into());
        self
    }

    /// Filter by RFQ creator user ID.
    pub fn rfq_creator_user_id(mut self, user_id: impl Into<String>) -> Self {
        self.rfq_creator_user_id = Some(user_id.into());
        self
    }

    /// Filter by RFQ creator subtrader ID (FCM members only).
    pub fn rfq_creator_subtrader_id(mut self, subtrader_id: impl Into<String>) -> Self {
        self.rfq_creator_subtrader_id = Some(subtrader_id.into());
        self
    }

    /// Filter by RFQ ID.
    pub fn rfq_id(mut self, rfq_id: impl Into<String>) -> Self {
        self.rfq_id = Some(rfq_id.into());
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        if let Some(ref cursor) = self.cursor {
            pairs.push(("cursor", cursor.clone()));
        }
        if let Some(ref ticker) = self.event_ticker {
            pairs.push(("event_ticker", ticker.clone()));
        }
        if let Some(ref ticker) = self.market_ticker {
            pairs.push(("market_ticker", ticker.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit", limit.to_string()));
        }
        if let Some(ref status) = self.status {
            pairs.push(("status", status.clone()));
        }
        if let Some(ref user_id) = self.quote_creator_user_id {
            pairs.push(("quote_creator_user_id", user_id.clone()));
        }
        if let Some(ref user_id) = self.rfq_creator_user_id {
            pairs.push(("rfq_creator_user_id", user_id.clone()));
        }
        if let Some(ref subtrader_id) = self.rfq_creator_subtrader_id {
            pairs.push(("rfq_creator_subtrader_id", subtrader_id.clone()));
        }
        if let Some(ref rfq_id) = self.rfq_id {
            pairs.push(("rfq_id", rfq_id.clone()));
        }

        pairs
    }
}

/// Request to create a quote.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateQuoteRequest {
    /// The ID of the RFQ to quote on
    pub rfq_id: String,

    /// Bid price for YES contracts in dollars
    pub yes_bid: String,

    /// Bid price for NO contracts in dollars
    pub no_bid: String,

    /// Whether to rest the remainder after execution
    pub rest_remainder: bool,
}

impl CreateQuoteRequest {
    /// Creates a new quote request.
    pub fn new(
        rfq_id: impl Into<String>,
        yes_bid: impl Into<String>,
        no_bid: impl Into<String>,
        rest_remainder: bool,
    ) -> Self {
        Self {
            rfq_id: rfq_id.into(),
            yes_bid: yes_bid.into(),
            no_bid: no_bid.into(),
            rest_remainder,
        }
    }
}

/// Request to accept a quote.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcceptQuoteRequest {
    /// The side of the quote to accept (yes or no)
    pub accepted_side: String,
}

impl AcceptQuoteRequest {
    /// Creates a new accept quote request.
    pub fn new(side: QuoteSide) -> Self {
        Self {
            accepted_side: match side {
                QuoteSide::Yes => "yes".to_string(),
                QuoteSide::No => "no".to_string(),
            },
        }
    }
}
