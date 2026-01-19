//! Structured Targets resource for the Kalshi API.
//!
//! This module provides access to structured target endpoints:
//! - GET /structured_targets - List structured targets with filtering
//! - GET /structured_targets/{structured_target_id} - Get a single structured target

pub mod types;

pub use types::*;

use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for structured target-related API operations.
///
/// Obtain this via `KalshiClient::structured_targets()`.
pub struct StructuredTargetsResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> StructuredTargetsResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Lists structured targets with optional filtering.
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
    /// let params = GetStructuredTargetsParams::new()
    ///     .target_type("player")
    ///     .competition("NBA")
    ///     .page_size(100);
    /// let response = client.structured_targets().get_structured_targets(params).await?;
    /// for target in response.structured_targets {
    ///     println!("{}: {:?}", target.id.unwrap_or_default(), target.name);
    /// }
    /// ```
    pub async fn get_structured_targets(&self, params: GetStructuredTargetsParams) -> Result<StructuredTargetsResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self.client.http_client
            .get(format!("{}/structured_targets", self.client.base_url));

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

    /// Gets a single structured target by ID.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `structured_target_id` - The structured target ID
    ///
    /// # Example
    ///
    /// ```ignore
    /// let target = client.structured_targets().get_structured_target("target-123").await?;
    /// if let Some(t) = target.structured_target {
    ///     println!("Name: {:?}", t.name);
    /// }
    /// ```
    pub async fn get_structured_target(&self, structured_target_id: &str) -> Result<StructuredTargetResponse> {
        let response = self.client.http_client
            .get(format!("{}/structured_targets/{}", self.client.base_url, structured_target_id))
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
