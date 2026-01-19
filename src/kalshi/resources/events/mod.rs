//! Events resource for the Kalshi API.
//!
//! This module provides access to event-related endpoints:
//! - GET /events - List events with optional filtering

pub mod types;

pub use types::*;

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
    /// // Get all open events
    /// let params = GetEventsParams::new()
    ///     .status(EventStatus::Open)
    ///     .limit(50);
    /// let response = client.events().get_events(params).await?;
    ///
    /// for event in response.events {
    ///     println!("{}: {}", event.event_ticker, event.title);
    /// }
    ///
    /// // Paginate through results
    /// if let Some(cursor) = response.cursor {
    ///     let next_page = client.events().get_events(
    ///         GetEventsParams::new().cursor(cursor)
    ///     ).await?;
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
}
