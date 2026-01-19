//! Request and response types for the FCM resource.
//!
//! FCM (Futures Commission Merchant) endpoints are for members with FCM access level.
//!
//! Note: FCM endpoints reuse Order/Position types from the portfolio module.

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /fcm/orders endpoint.
#[derive(Debug, Clone)]
pub struct GetFcmOrdersParams {
    pub(crate) subtrader_id: String,
    pub(crate) cursor: Option<String>,
    pub(crate) event_ticker: Option<String>,
    pub(crate) ticker: Option<String>,
    pub(crate) min_ts: Option<i64>,
    pub(crate) max_ts: Option<i64>,
    pub(crate) status: Option<String>,
    pub(crate) limit: Option<i32>,
}

impl GetFcmOrdersParams {
    /// Create a new params builder with required subtrader_id.
    pub fn new(subtrader_id: impl Into<String>) -> Self {
        Self {
            subtrader_id: subtrader_id.into(),
            cursor: None,
            event_ticker: None,
            ticker: None,
            min_ts: None,
            max_ts: None,
            status: None,
            limit: None,
        }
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
    pub fn ticker(mut self, ticker: impl Into<String>) -> Self {
        self.ticker = Some(ticker.into());
        self
    }

    /// Filter orders after this timestamp.
    pub fn min_ts(mut self, ts: i64) -> Self {
        self.min_ts = Some(ts);
        self
    }

    /// Filter orders before this timestamp.
    pub fn max_ts(mut self, ts: i64) -> Self {
        self.max_ts = Some(ts);
        self
    }

    /// Filter by status (resting, canceled, executed).
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Set page size limit (1-1000, default 100).
    pub fn limit(mut self, limit: i32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        pairs.push(("subtrader_id", self.subtrader_id.clone()));

        if let Some(ref cursor) = self.cursor {
            pairs.push(("cursor", cursor.clone()));
        }
        if let Some(ref ticker) = self.event_ticker {
            pairs.push(("event_ticker", ticker.clone()));
        }
        if let Some(ref ticker) = self.ticker {
            pairs.push(("ticker", ticker.clone()));
        }
        if let Some(ts) = self.min_ts {
            pairs.push(("min_ts", ts.to_string()));
        }
        if let Some(ts) = self.max_ts {
            pairs.push(("max_ts", ts.to_string()));
        }
        if let Some(ref status) = self.status {
            pairs.push(("status", status.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit", limit.to_string()));
        }

        pairs
    }
}

/// Parameters for GET /fcm/positions endpoint.
#[derive(Debug, Clone)]
pub struct GetFcmPositionsParams {
    pub(crate) subtrader_id: String,
    pub(crate) ticker: Option<String>,
    pub(crate) event_ticker: Option<String>,
    pub(crate) count_filter: Option<String>,
    pub(crate) settlement_status: Option<String>,
    pub(crate) limit: Option<i32>,
    pub(crate) cursor: Option<String>,
}

impl GetFcmPositionsParams {
    /// Create a new params builder with required subtrader_id.
    pub fn new(subtrader_id: impl Into<String>) -> Self {
        Self {
            subtrader_id: subtrader_id.into(),
            ticker: None,
            event_ticker: None,
            count_filter: None,
            settlement_status: None,
            limit: None,
            cursor: None,
        }
    }

    /// Filter by market ticker.
    pub fn ticker(mut self, ticker: impl Into<String>) -> Self {
        self.ticker = Some(ticker.into());
        self
    }

    /// Filter by event ticker.
    pub fn event_ticker(mut self, ticker: impl Into<String>) -> Self {
        self.event_ticker = Some(ticker.into());
        self
    }

    /// Filter by fields with non-zero values (comma-separated).
    pub fn count_filter(mut self, filter: impl Into<String>) -> Self {
        self.count_filter = Some(filter.into());
        self
    }

    /// Filter by settlement status (all, unsettled, settled).
    pub fn settlement_status(mut self, status: impl Into<String>) -> Self {
        self.settlement_status = Some(status.into());
        self
    }

    /// Set page size limit (1-1000, default 100).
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

        pairs.push(("subtrader_id", self.subtrader_id.clone()));

        if let Some(ref ticker) = self.ticker {
            pairs.push(("ticker", ticker.clone()));
        }
        if let Some(ref ticker) = self.event_ticker {
            pairs.push(("event_ticker", ticker.clone()));
        }
        if let Some(ref filter) = self.count_filter {
            pairs.push(("count_filter", filter.clone()));
        }
        if let Some(ref status) = self.settlement_status {
            pairs.push(("settlement_status", status.clone()));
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
