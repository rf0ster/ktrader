//! Request and response types for the Exchange resource.

use serde::{Deserialize, Serialize};

/// Response from GET /exchange/status
///
/// This endpoint is public (no authentication required).
#[derive(Debug, Deserialize, Serialize)]
pub struct ExchangeStatus {
    /// Whether the exchange is currently open for trading
    pub trading_active: bool,

    /// Whether the exchange is in maintenance mode
    pub exchange_active: bool,

    /// Estimated time when the exchange will resume (ISO 8601 format)
    pub exchange_estimated_resume_time: Option<String>,
}
