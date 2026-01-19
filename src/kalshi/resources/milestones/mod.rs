//! Milestones resource for the Kalshi API.
//!
//! This module provides access to milestone-related endpoints:
//! - GET /milestones - List milestones with filtering
//! - GET /milestones/{milestone_id} - Get a single milestone

pub mod types;

pub use types::*;

use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for milestone-related API operations.
///
/// Obtain this via `KalshiClient::milestones()`.
pub struct MilestonesResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> MilestonesResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Gets a single milestone by ID.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `milestone_id` - The milestone ID
    ///
    /// # Example
    ///
    /// ```ignore
    /// let milestone = client.milestones().get_milestone("milestone-123").await?;
    /// println!("Title: {}", milestone.milestone.title);
    /// ```
    pub async fn get_milestone(&self, milestone_id: &str) -> Result<MilestoneResponse> {
        let response = self.client.http_client
            .get(format!("{}/milestones/{}", self.client.base_url, milestone_id))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Lists milestones with optional filtering.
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
    /// let params = GetMilestonesParams::new(50)
    ///     .category("sports")
    ///     .competition("NBA");
    /// let response = client.milestones().get_milestones(params).await?;
    /// for milestone in response.milestones {
    ///     println!("{}: {}", milestone.id, milestone.title);
    /// }
    /// ```
    pub async fn get_milestones(&self, params: GetMilestonesParams) -> Result<MilestonesResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self.client.http_client
            .get(format!("{}/milestones", self.client.base_url));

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
