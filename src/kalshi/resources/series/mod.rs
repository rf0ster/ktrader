//! Series resource for the Kalshi API.
//!
//! This module provides access to series-related endpoints:
//! - GET /series - List series with optional filtering
//! - GET /series/{series_ticker} - Get a single series by ticker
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

    /// Gets a single series by ticker.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `series_ticker` - The series ticker (e.g., "INXD")
    /// * `params` - Query parameters. Use `GetSeriesByTickerParams::new()` to build.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetSeriesByTickerParams::new().include_volume(true);
    /// let series = client.series().get_series_by_ticker("INXD", params).await?;
    /// println!("Series: {}", series.series.title);
    /// ```
    pub async fn get_series_by_ticker(
        &self,
        series_ticker: &str,
        params: GetSeriesByTickerParams,
    ) -> Result<SingleSeriesResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self
            .client
            .http_client
            .get(format!("{}/series/{}", self.client.base_url, series_ticker));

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

    /// Gets series fee changes.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters for filtering. Use `GetSeriesFeeChangesParams::new()` to build.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetSeriesFeeChangesParams::new()
    ///     .series_ticker("INXD")
    ///     .show_historical(true);
    /// let response = client.series().get_series_fee_changes(params).await?;
    ///
    /// for fee_change in response.series_fee_change_arr {
    ///     println!("{}: {} -> {}", fee_change.series_ticker, fee_change.fee_type, fee_change.scheduled_ts);
    /// }
    /// ```
    pub async fn get_series_fee_changes(
        &self,
        params: GetSeriesFeeChangesParams,
    ) -> Result<SeriesFeeChangesResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self
            .client
            .http_client
            .get(format!("{}/series/fee_changes", self.client.base_url));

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
