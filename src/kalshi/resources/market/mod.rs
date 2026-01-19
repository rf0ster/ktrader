//! Market resource for the Kalshi API.
//!
//! This module provides access to market-related endpoints:
//! - GET /markets - List markets with optional filtering
//! - GET /markets/{ticker} - Get a single market by ticker
//! - GET /markets/{ticker}/orderbook - Get market orderbook (authenticated)
//! - GET /markets/candlesticks - Batch get market candlestick data
//! - GET /markets/trades - Get market trades

pub mod types;

pub use types::*;

use crate::kalshi::auth::{create_auth_headers, AuthHeaders};
use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for market-related API operations.
///
/// Obtain this via `KalshiClient::market()`.
pub struct MarketResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> MarketResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Lists markets with optional filtering.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters for filtering. Use `GetMarketsParams::new()` to build.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetMarketsParams::new()
    ///     .status(MarketStatus::Open)
    ///     .limit(50);
    /// let response = client.market().get_markets(params).await?;
    ///
    /// for market in response.markets {
    ///     println!("{}: {}", market.ticker, market.yes_sub_title);
    /// }
    /// ```
    pub async fn get_markets(&self, params: GetMarketsParams) -> Result<MarketsResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self
            .client
            .http_client
            .get(format!("{}/markets", self.client.base_url));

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

    /// Gets a single market by ticker.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `ticker` - The market ticker (e.g., "INXD-24JAN01-T3500")
    ///
    /// # Example
    ///
    /// ```ignore
    /// let market = client.market().get_market("INXD-24JAN01-T3500").await?;
    /// println!("YES ask: {}", market.market.yes_ask_dollars);
    /// ```
    pub async fn get_market(&self, ticker: &str) -> Result<MarketResponse> {
        let response = self
            .client
            .http_client
            .get(format!("{}/markets/{}", self.client.base_url, ticker))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Gets the orderbook for a market.
    ///
    /// This is an authenticated endpoint.
    ///
    /// # Arguments
    ///
    /// * `ticker` - The market ticker
    /// * `params` - Optional query parameters
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetOrderbookParams::new().depth(10);
    /// let orderbook = client.market().get_orderbook("INXD-24JAN01-T3500", params).await?;
    /// for level in orderbook.orderbook_fp.yes_dollars {
    ///     println!("YES: {} @ {}", level[1], level[0]);
    /// }
    /// ```
    pub async fn get_orderbook(
        &self,
        ticker: &str,
        params: GetOrderbookParams,
    ) -> Result<OrderbookResponse> {
        let path = format!("/trade-api/v2/markets/{}/orderbook", ticker);
        let auth = create_auth_headers(
            &self.client.api_key,
            &self.client.rsa_key_path,
            "GET",
            &path,
        )?;

        let query_pairs = params.to_query_pairs();

        let mut request = self
            .client
            .http_client
            .get(format!(
                "{}/markets/{}/orderbook",
                self.client.base_url, ticker
            ))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature);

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

    /// Batch gets candlestick data for multiple markets.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters including market tickers, timestamps, and period interval
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = BatchGetCandlesticksParams::new(
    ///     "INXD-24JAN01-T3500,INXD-24JAN01-T3600",
    ///     1704067200,  // start_ts
    ///     1704153600,  // end_ts
    ///     60,          // period_interval in minutes (1 hour)
    /// );
    /// let response = client.market().batch_get_candlesticks(params).await?;
    /// for market in response.markets {
    ///     println!("Market: {}", market.market_ticker);
    ///     for candle in market.candlesticks {
    ///         println!("  Close: {:?}", candle.price.close_dollars);
    ///     }
    /// }
    /// ```
    pub async fn batch_get_candlesticks(
        &self,
        params: BatchGetCandlesticksParams,
    ) -> Result<BatchGetMarketCandlesticksResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self
            .client
            .http_client
            .get(format!("{}/markets/candlesticks", self.client.base_url));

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

    /// Gets trades for markets.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters for filtering trades
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetTradesParams::new()
    ///     .ticker("INXD-24JAN01-T3500")
    ///     .limit(100);
    /// let trades = client.market().get_trades(params).await?;
    /// for trade in trades.trades {
    ///     println!("Trade: {} contracts @ {}", trade.count, trade.yes_price_dollars);
    /// }
    /// ```
    pub async fn get_trades(&self, params: GetTradesParams) -> Result<TradesResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self
            .client
            .http_client
            .get(format!("{}/markets/trades", self.client.base_url));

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
