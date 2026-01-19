//! Market resource for the Kalshi API.
//!
//! This module provides access to market-related endpoints:
//! - GET /markets - List markets with optional filtering

pub mod types;

pub use types::*;

use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for market-related API operations.
///
/// Obtain this via `KalshiClient::market()`.
pub struct MarketResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> MarketResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Lists markets with optional filtering.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters for filtering. Use `GetMarketsParams::new()` to build.
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Get all open markets
    /// let params = GetMarketsParams::new()
    ///     .status(MarketStatus::Open)
    ///     .limit(50);
    /// let response = client.market().list(params).await?;
    ///
    /// for market in response.markets {
    ///     println!("{}: {}", market.ticker, market.yes_sub_title);
    /// }
    ///
    /// // Paginate through results
    /// if let Some(cursor) = response.cursor {
    ///     let next_page = client.market().list(
    ///         GetMarketsParams::new().cursor(cursor)
    ///     ).await?;
    /// }
    /// ```
    pub async fn get_markets(&self, params: GetMarketsParams) -> Result<MarketsResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self
            .client
            .http_client
            .get(format!("{}/markets", self.client.base_url));

        // Add query parameters
        for (key, value) in query_pairs {
            request = request.query(&[(key, value)]);
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }
}
