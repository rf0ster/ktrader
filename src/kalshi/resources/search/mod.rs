//! Search resource for the Kalshi API.
//!
//! This module provides access to search-related endpoints:
//! - GET /search/tags_by_categories - Get tags organized by series categories
//! - GET /search/filters_by_sport - Get filters organized by sport

pub mod types;

pub use types::*;

use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for search-related API operations.
///
/// Obtain this via `KalshiClient::search()`.
pub struct SearchResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> SearchResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Gets tags organized by series categories.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let tags = client.search().get_tags_by_categories().await?;
    /// for (category, tags) in tags.tags_by_categories {
    ///     println!("{}: {:?}", category, tags);
    /// }
    /// ```
    pub async fn get_tags_by_categories(&self) -> Result<TagsByCategoriesResponse> {
        let response = self.client.http_client
            .get(format!("{}/search/tags_by_categories", self.client.base_url))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Gets filters organized by sport.
    ///
    /// Returns filtering options available for each sport, including scopes
    /// and competitions. Also provides an ordered list of sports for display.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let filters = client.search().get_filters_by_sport().await?;
    /// for sport in &filters.sport_ordering {
    ///     if let Some(details) = filters.filters_by_sports.get(sport) {
    ///         println!("{}: {:?}", sport, details.competitions);
    ///     }
    /// }
    /// ```
    pub async fn get_filters_by_sport(&self) -> Result<FiltersBySportsResponse> {
        let response = self.client.http_client
            .get(format!("{}/search/filters_by_sport", self.client.base_url))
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
