//! Series resource for the Kalshi API.
//!
//! This module provides access to series-related endpoints:
//! - GET /series - List series with optional filtering
//!
//! A series represents a template for recurring events that follow the same
//! format and rules (e.g., "Monthly Jobs Report", "Weekly Initial Jobless Claims").

pub mod types;

pub use types::*;

use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for series-related API operations.
///
/// Obtain this via `KalshiClient::series()`.
pub struct SeriesResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> SeriesResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Lists series with optional filtering.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters for filtering. Use `GetSeriesParams::new()` to build.
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Get all series in economics category
    /// let params = GetSeriesParams::new()
    ///     .category("economics")
    ///     .include_volume(true);
    /// let response = client.series().get_series(params).await?;
    ///
    /// for series in response.series {
    ///     println!("{}: {}", series.ticker, series.title);
    /// }
    /// ```
    pub async fn get_series(&self, params: GetSeriesParams) -> Result<SeriesResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self
            .client
            .http_client
            .get(format!("{}/series", self.client.base_url));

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
