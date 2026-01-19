//! Live Data resource for the Kalshi API.
//!
//! This module provides access to live data endpoints:
//! - GET /live_data/{type}/milestone/{milestone_id} - Get live data for a milestone
//! - GET /live_data/batch - Get live data for multiple milestones

pub mod types;

pub use types::*;

use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for live data-related API operations.
///
/// Obtain this via `KalshiClient::live_data()`.
pub struct LiveDataResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> LiveDataResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Gets live data for a specific milestone.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `data_type` - Type of live data
    /// * `milestone_id` - Milestone ID
    ///
    /// # Example
    ///
    /// ```ignore
    /// let data = client.live_data().get_live_data("sports", "milestone-123").await?;
    /// println!("Data: {:?}", data.live_data.details);
    /// ```
    pub async fn get_live_data(&self, data_type: &str, milestone_id: &str) -> Result<LiveDataResponse> {
        let response = self.client.http_client
            .get(format!(
                "{}/live_data/{}/milestone/{}",
                self.client.base_url, data_type, milestone_id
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

    /// Gets live data for multiple milestones.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `milestone_ids` - Array of milestone IDs (max 100)
    ///
    /// # Example
    ///
    /// ```ignore
    /// let data = client.live_data().get_live_datas(&["id1", "id2"]).await?;
    /// for item in data.live_datas {
    ///     println!("{}: {:?}", item.milestone_id, item.details);
    /// }
    /// ```
    pub async fn get_live_datas(&self, milestone_ids: &[&str]) -> Result<LiveDatasResponse> {
        let mut request = self.client.http_client
            .get(format!("{}/live_data/batch", self.client.base_url));

        for id in milestone_ids {
            request = request.query(&[("milestone_ids", *id)]);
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
