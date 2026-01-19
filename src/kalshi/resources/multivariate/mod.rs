//! Multivariate Event Collections resource for the Kalshi API.
//!
//! This module provides access to multivariate event collection endpoints:
//! - GET /multivariate_event_collections - List collections
//! - GET /multivariate_event_collections/{collection_ticker} - Get collection
//! - POST /multivariate_event_collections/{collection_ticker} - Create market
//! - PUT /multivariate_event_collections/{collection_ticker}/lookup - Lookup tickers
//! - GET /multivariate_event_collections/{collection_ticker}/lookup - Get lookup history

pub mod types;

pub use types::*;

use crate::kalshi::auth::{create_auth_headers, AuthHeaders};
use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for multivariate event collection-related API operations.
///
/// Obtain this via `KalshiClient::multivariate()`.
pub struct MultivariateResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> MultivariateResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Lists multivariate event collections with optional filtering.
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
    /// let params = GetMultivariateCollectionsParams::new()
    ///     .status(CollectionStatus::Open)
    ///     .limit(50);
    /// let collections = client.multivariate().get_collections(params).await?;
    /// for collection in collections.multivariate_contracts {
    ///     println!("{}: {}", collection.collection_ticker, collection.title);
    /// }
    /// ```
    pub async fn get_collections(&self, params: GetMultivariateCollectionsParams) -> Result<MultivariateEventCollectionsResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self.client.http_client
            .get(format!("{}/multivariate_event_collections", self.client.base_url));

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

    /// Gets a single multivariate event collection by ticker.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `collection_ticker` - The collection ticker
    ///
    /// # Example
    ///
    /// ```ignore
    /// let collection = client.multivariate().get_collection("COLLECTION-TICKER").await?;
    /// println!("Title: {}", collection.multivariate_contract.title);
    /// ```
    pub async fn get_collection(&self, collection_ticker: &str) -> Result<MultivariateEventCollectionResponse> {
        let response = self.client.http_client
            .get(format!("{}/multivariate_event_collections/{}", self.client.base_url, collection_ticker))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Creates a market in a multivariate event collection.
    ///
    /// This endpoint must be hit at least once before trading or looking up a market.
    ///
    /// # Arguments
    ///
    /// * `collection_ticker` - The collection ticker
    /// * `request` - The create market request
    ///
    /// # Example
    ///
    /// ```ignore
    /// let pairs = vec![
    ///     TickerPair::new("MARKET-1", "EVENT-1", TickerSide::Yes),
    ///     TickerPair::new("MARKET-2", "EVENT-2", TickerSide::No),
    /// ];
    /// let request = CreateMarketInCollectionRequest::new(pairs);
    /// let result = client.multivariate().create_market("COLLECTION-TICKER", request).await?;
    /// ```
    pub async fn create_market(&self, collection_ticker: &str, request: CreateMarketInCollectionRequest) -> Result<CreateMarketInCollectionResponse> {
        let path = format!("/trade-api/v2/multivariate_event_collections/{}", collection_ticker);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", &path)?;

        let response = self.client.http_client
            .post(format!("{}/multivariate_event_collections/{}", self.client.base_url, collection_ticker))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Looks up tickers for a market in a multivariate event collection.
    ///
    /// Returns 404 if CreateMarketInCollectionRequest has never been hit
    /// with that variable combination before.
    ///
    /// # Arguments
    ///
    /// * `collection_ticker` - The collection ticker
    /// * `request` - The lookup request
    ///
    /// # Example
    ///
    /// ```ignore
    /// let pairs = vec![
    ///     TickerPair::new("MARKET-1", "EVENT-1", TickerSide::Yes),
    /// ];
    /// let request = LookupTickersRequest::new(pairs);
    /// let result = client.multivariate().lookup_tickers("COLLECTION-TICKER", request).await?;
    /// println!("Market: {}, Event: {}", result.market_ticker, result.event_ticker);
    /// ```
    pub async fn lookup_tickers(&self, collection_ticker: &str, request: LookupTickersRequest) -> Result<LookupTickersResponse> {
        let path = format!("/trade-api/v2/multivariate_event_collections/{}/lookup", collection_ticker);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "PUT", &path)?;

        let response = self.client.http_client
            .put(format!("{}/multivariate_event_collections/{}/lookup", self.client.base_url, collection_ticker))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Gets lookup history for a collection.
    ///
    /// Retrieves which markets were recently looked up.
    ///
    /// # Arguments
    ///
    /// * `collection_ticker` - The collection ticker
    /// * `lookback_seconds` - Number of seconds to look back (10, 60, 300, or 3600)
    ///
    /// # Example
    ///
    /// ```ignore
    /// let history = client.multivariate().get_lookup_history("COLLECTION-TICKER", 300).await?;
    /// for entry in history.lookup_history {
    ///     println!("{}: {}", entry.market_ticker, entry.lookup_ts);
    /// }
    /// ```
    pub async fn get_lookup_history(&self, collection_ticker: &str, lookback_seconds: i32) -> Result<LookupHistoryResponse> {
        let response = self.client.http_client
            .get(format!("{}/multivariate_event_collections/{}/lookup", self.client.base_url, collection_ticker))
            .query(&[("lookback_seconds", lookback_seconds.to_string())])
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
