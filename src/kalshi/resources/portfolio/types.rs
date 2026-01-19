//! Request and response types for the Portfolio resource.

use serde::{Deserialize, Serialize};

/// Response from GET /portfolio/balance
///
/// All monetary values are in cents. Divide by 100 to get dollars.
#[derive(Debug, Deserialize, Serialize)]
pub struct PortfolioBalance {
    /// Member's available balance in cents.
    pub balance: i64,

    /// Member's portfolio value in cents.
    pub portfolio_value: i64,

    /// Unix timestamp of the last update to the balance.
    pub updated_ts: i64,
}
