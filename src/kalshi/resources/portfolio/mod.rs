//! Portfolio resource for the Kalshi API.
//!
//! This module provides access to portfolio-related endpoints:
//! - GET /portfolio/balance - Get account balance

mod types;

pub use types::*;

use crate::kalshi::auth::{create_auth_headers, AuthHeaders};
use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for portfolio-related API operations.
///
/// Obtain this via `KalshiClient::portfolio()`.
pub struct PortfolioResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> PortfolioResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Gets your portfolio balance from Kalshi.
    ///
    /// This is an authenticated endpoint requiring valid API credentials.
    ///
    /// # Returns
    ///
    /// - `balance` - Cash available for trading (in cents)
    /// - `portfolio_value` - Current value of all positions (in cents)
    /// - `updated_ts` - Unix timestamp of last balance update
    ///
    /// # Example
    ///
    /// ```ignore
    /// let balance = client.portfolio().get_balance().await?;
    /// println!("Available: ${:.2}", balance.balance as f64 / 100.0);
    /// ```
    pub async fn get_balance(&self) -> Result<PortfolioBalance> {
        let path = "/trade-api/v2/portfolio/balance";

        let auth = create_auth_headers(
            &self.client.api_key,
            &self.client.rsa_key_path,
            "GET",
            path,
        )?;

        let response = self
            .client
            .http_client
            .get(format!("{}/portfolio/balance", self.client.base_url))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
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
