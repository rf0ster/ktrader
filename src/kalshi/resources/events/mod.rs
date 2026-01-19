//! Events resource for the Kalshi API.
//!
//! This module provides access to event-related endpoints:
//! - GET /events - List events with optional filtering
//! - GET /events/{event_ticker} - Get a single event by ticker
//! - GET /events/{event_ticker}/metadata - Get event metadata
//! - GET /events/multivariate - List multivariate events
//! - GET /series/{series_ticker}/events/{ticker}/candlesticks - Get event candlesticks (authenticated)
//! - GET /series/{series_ticker}/events/{ticker}/forecast_percentile_history - Get forecast percentile history (authenticated)

pub mod types;

pub use types::*;

use crate::kalshi::auth::{create_auth_headers, AuthHeaders};
use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for event-related API operations.
///
/// Obtain this via `KalshiClient::events()`.
pub struct EventsResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> EventsResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Lists events with optional filtering.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters for filtering. Use `GetEventsParams::new()` to build.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetEventsParams::new()
    ///     .status(EventStatus::Open)
    ///     .limit(50);
    /// let response = client.events().get_events(params).await?;
    ///
    /// for event in response.events {
    ///     println!("{}: {}", event.event_ticker, event.title);
    /// }
    /// ```
    pub async fn get_events(&self, params: GetEventsParams) -> Result<EventsResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self
            .client
            .http_client
            .get(format!("{}/events", self.client.base_url));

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

    /// Gets a single event by ticker.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `event_ticker` - The event ticker
    /// * `params` - Query parameters for the request
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetEventParams::new().with_nested_markets(true);
    /// let event = client.events().get_event("PRES-2024", params).await?;
    /// println!("Event: {}", event.event.title);
    /// ```
    pub async fn get_event(
        &self,
        event_ticker: &str,
        params: GetEventParams,
    ) -> Result<EventResponse> {
        let mut request = self.client.http_client.get(format!(
            "{}/events/{}",
            self.client.base_url, event_ticker
        ));

        if let Some(true) = params.with_nested_markets {
            request = request.query(&[("with_nested_markets", "true")]);
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Gets metadata for an event.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `event_ticker` - The event ticker
    ///
    /// # Example
    ///
    /// ```ignore
    /// let metadata = client.events().get_event_metadata("PRES-2024").await?;
    /// println!("Image URL: {}", metadata.image_url);
    /// ```
    pub async fn get_event_metadata(&self, event_ticker: &str) -> Result<EventMetadataResponse> {
        let response = self
            .client
            .http_client
            .get(format!(
                "{}/events/{}/metadata",
                self.client.base_url, event_ticker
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

    /// Lists multivariate events.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters for filtering
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetMultivariateEventsParams::new()
    ///     .status(EventStatus::Open)
    ///     .limit(50);
    /// let response = client.events().get_multivariate_events(params).await?;
    /// ```
    pub async fn get_multivariate_events(
        &self,
        params: GetMultivariateEventsParams,
    ) -> Result<MultivariateEventsResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self
            .client
            .http_client
            .get(format!("{}/events/multivariate", self.client.base_url));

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

    /// Gets candlestick data for an event.
    ///
    /// This is an authenticated endpoint - requires API key.
    ///
    /// # Arguments
    ///
    /// * `series_ticker` - The series ticker
    /// * `event_ticker` - The event ticker
    /// * `params` - Query parameters including start_ts, end_ts, and period_interval
    ///
    /// # Example
    ///
    /// ```ignore
    /// use kalshi::resources::events::{GetEventCandlesticksParams, CandlestickPeriodInterval};
    ///
    /// let params = GetEventCandlesticksParams::new(
    ///     1704067200,  // start_ts
    ///     1704153600,  // end_ts
    ///     CandlestickPeriodInterval::OneHour,
    /// );
    /// let response = client.events().get_event_candlesticks("KXSERIES", "KXEVENT", params).await?;
    /// ```
    pub async fn get_event_candlesticks(
        &self,
        series_ticker: &str,
        event_ticker: &str,
        params: GetEventCandlesticksParams,
    ) -> Result<EventCandlesticksResponse> {
        let path = format!(
            "/trade-api/v2/series/{}/events/{}/candlesticks",
            series_ticker, event_ticker
        );
        let auth =
            create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", &path)?;

        let mut request = self
            .client
            .http_client
            .get(format!(
                "{}/series/{}/events/{}/candlesticks",
                self.client.base_url, series_ticker, event_ticker
            ))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature);

        for (key, value) in params.to_query_pairs() {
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

    /// Gets forecast percentile history for an event.
    ///
    /// This is an authenticated endpoint - requires API key.
    ///
    /// # Arguments
    ///
    /// * `series_ticker` - The series ticker
    /// * `event_ticker` - The event ticker
    /// * `params` - Query parameters including percentiles, start_ts, end_ts, and period_interval
    ///
    /// # Example
    ///
    /// ```ignore
    /// use kalshi::resources::events::{GetForecastPercentileHistoryParams, ForecastPeriodInterval};
    ///
    /// let params = GetForecastPercentileHistoryParams::new(
    ///     vec![2500, 5000, 7500],  // 25th, 50th, 75th percentiles
    ///     1704067200,  // start_ts
    ///     1704153600,  // end_ts
    ///     ForecastPeriodInterval::OneHour,
    /// );
    /// let response = client.events().get_forecast_percentile_history("KXSERIES", "KXEVENT", params).await?;
    /// ```
    pub async fn get_forecast_percentile_history(
        &self,
        series_ticker: &str,
        event_ticker: &str,
        params: GetForecastPercentileHistoryParams,
    ) -> Result<ForecastPercentilesHistoryResponse> {
        let path = format!(
            "/trade-api/v2/series/{}/events/{}/forecast_percentile_history",
            series_ticker, event_ticker
        );
        let auth =
            create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", &path)?;

        let mut request = self
            .client
            .http_client
            .get(format!(
                "{}/series/{}/events/{}/forecast_percentile_history",
                self.client.base_url, series_ticker, event_ticker
            ))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature);

        for (key, value) in params.to_query_pairs() {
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
