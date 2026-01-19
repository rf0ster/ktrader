//! Exchange resource for the Kalshi API.
//!
//! This module provides access to exchange-related endpoints:
//! - GET /exchange/status - Get exchange status (public)
//! - GET /exchange/announcements - Get exchange announcements (public)
//! - GET /exchange/schedule - Get exchange schedule (public)
//! - GET /exchange/user_data_timestamp - Get user data timestamp (public)
//! - GET /series/fee_changes - Get series fee changes (public)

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

    /// Gets all exchange-wide announcements.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let response = client.exchange().get_announcements().await?;
    /// for announcement in response.announcements {
    ///     println!("[{:?}] {}", announcement.announcement_type, announcement.message);
    /// }
    /// ```
    pub async fn get_announcements(&self) -> Result<AnnouncementsResponse> {
        let response = self
            .client
            .http_client
            .get(format!("{}/exchange/announcements", self.client.base_url))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Gets the exchange schedule.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let response = client.exchange().get_schedule().await?;
    /// for window in response.schedule.maintenance_windows {
    ///     println!("Maintenance: {} - {}", window.start_datetime, window.end_datetime);
    /// }
    /// ```
    pub async fn get_schedule(&self) -> Result<ScheduleResponse> {
        let response = self
            .client
            .http_client
            .get(format!("{}/exchange/schedule", self.client.base_url))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Gets the user data timestamp.
    ///
    /// This provides an approximate indication of when user data endpoints
    /// were last validated. Useful for determining data freshness.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let response = client.exchange().get_user_data_timestamp().await?;
    /// println!("Data as of: {}", response.as_of_time);
    /// ```
    pub async fn get_user_data_timestamp(&self) -> Result<UserDataTimestampResponse> {
        let response = self
            .client
            .http_client
            .get(format!(
                "{}/exchange/user_data_timestamp",
                self.client.base_url
            ))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Gets fee changes for series.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters for filtering. Use `GetFeeChangesParams::new()` to build.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetFeeChangesParams::new()
    ///     .series_ticker("INXD")
    ///     .show_historical(true);
    /// let response = client.exchange().get_fee_changes(params).await?;
    /// for change in response.series_fee_change_arr {
    ///     println!("{}: {} -> {}", change.series_ticker, change.fee_type, change.fee_multiplier);
    /// }
    /// ```
    pub async fn get_fee_changes(&self, params: GetFeeChangesParams) -> Result<FeeChangesResponse> {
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
