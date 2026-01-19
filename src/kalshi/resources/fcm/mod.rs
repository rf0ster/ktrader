//! FCM resource for the Kalshi API.
//!
//! This module provides access to FCM (Futures Commission Merchant) endpoints:
//! - GET /fcm/orders - Get orders filtered by subtrader ID
//! - GET /fcm/positions - Get positions filtered by subtrader ID
//!
//! These endpoints require FCM member access level.

pub mod types;

pub use types::*;

use crate::kalshi::auth::{create_auth_headers, AuthHeaders};
use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};
use crate::kalshi::resources::portfolio::{OrdersResponse, PositionsResponse};

/// Handle for FCM-related API operations.
///
/// Obtain this via `KalshiClient::fcm()`.
pub struct FcmResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> FcmResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Gets orders filtered by subtrader ID (FCM members only).
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters including required subtrader_id
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetFcmOrdersParams::new("subtrader-123")
    ///     .status("resting")
    ///     .limit(100);
    /// let orders = client.fcm().get_orders(params).await?;
    /// for order in orders.orders {
    ///     println!("{}: {}", order.order_id, order.ticker);
    /// }
    /// ```
    pub async fn get_orders(&self, params: GetFcmOrdersParams) -> Result<OrdersResponse> {
        let path = "/trade-api/v2/fcm/orders";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let mut request = self.client.http_client
            .get(format!("{}/fcm/orders", self.client.base_url))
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

    /// Gets positions filtered by subtrader ID (FCM members only).
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters including required subtrader_id
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetFcmPositionsParams::new("subtrader-123")
    ///     .settlement_status("unsettled")
    ///     .limit(100);
    /// let positions = client.fcm().get_positions(params).await?;
    /// for position in positions.market_positions {
    ///     println!("{}: {}", position.ticker, position.position);
    /// }
    /// ```
    pub async fn get_positions(&self, params: GetFcmPositionsParams) -> Result<PositionsResponse> {
        let path = "/trade-api/v2/fcm/positions";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let mut request = self.client.http_client
            .get(format!("{}/fcm/positions", self.client.base_url))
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
