//! Exchange resource for the Kalshi API.
//!
//! This module provides access to exchange-related endpoints:
//! - GET /exchange/status - Get exchange status (public)

mod types;

pub use types::*;

use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for exchange-related API operations.
///
/// Obtain this via `KalshiClient::exchange()`.
pub struct ExchangeResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> ExchangeResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Gets the current exchange status.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let status = client.exchange().get_status().await?;
    /// if status.trading_active {
    ///     println!("Exchange is open for trading!");
    /// }
    /// ```
    pub async fn get_status(&self) -> Result<ExchangeStatus> {
        let response = self
            .client
            .http_client
            .get(format!("{}/exchange/status", self.client.base_url))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }
}
