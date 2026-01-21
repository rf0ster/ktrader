//! Portfolio resource for the Kalshi API.
//!
//! This module provides access to portfolio-related endpoints:
//! - GET /portfolio/balance - Get account balance
//! - GET /portfolio/orders - List orders
//! - POST /portfolio/orders - Create order
//! - GET /portfolio/orders/{order_id} - Get order
//! - DELETE /portfolio/orders/{order_id} - Cancel order
//! - POST /portfolio/orders/batched - Batch create orders
//! - DELETE /portfolio/orders/batched - Batch cancel orders
//! - POST /portfolio/orders/{order_id}/amend - Amend order
//! - POST /portfolio/orders/{order_id}/decrease - Decrease order
//! - GET /portfolio/orders/queue_positions - Get queue positions
//! - GET /portfolio/orders/{order_id}/queue_position - Get order queue position
//! - GET /portfolio/order_groups - List order groups
//! - POST /portfolio/order_groups/create - Create order group
//! - GET /portfolio/order_groups/{order_group_id} - Get order group
//! - DELETE /portfolio/order_groups/{order_group_id} - Delete order group
//! - PUT /portfolio/order_groups/{order_group_id}/reset - Reset order group
//! - GET /portfolio/positions - Get positions
//! - GET /portfolio/settlements - Get settlements
//! - GET /portfolio/summary/total_resting_order_value - Get resting order value
//! - GET /portfolio/fills - Get fills
//! - POST /portfolio/subaccounts - Create subaccount
//! - GET /portfolio/subaccounts - Get subaccount count
//! - POST /portfolio/subaccounts/transfer - Create subaccount transfer
//! - GET /portfolio/subaccounts/balances - Get subaccount balances
//! - GET /portfolio/subaccounts/transfers - Get subaccount transfers

mod types;

pub use types::*;

use crate::kalshi::auth::{create_auth_headers, AuthHeaders};
use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for portfolio-related API operations.
///
/// Obtain this via `KalshiClient::portfolio()`.
pub struct PortfolioResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> PortfolioResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    // =========================================================================
    // BALANCE ENDPOINTS
    // =========================================================================

    /// Gets your portfolio balance from Kalshi.
    pub async fn get_balance(&self) -> Result<PortfolioBalance> {
        let path = "/trade-api/v2/portfolio/balance";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let response = self.client.http_client
            .get(format!("{}/portfolio/balance", self.client.base_url))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Gets total resting order value.
    pub async fn get_resting_order_value(&self) -> Result<RestingOrderValueResponse> {
        let path = "/trade-api/v2/portfolio/summary/total_resting_order_value";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let response = self.client.http_client
            .get(format!("{}/portfolio/summary/total_resting_order_value", self.client.base_url))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    // =========================================================================
    // ORDER ENDPOINTS
    // =========================================================================

    /// Lists orders with optional filtering.
    pub async fn get_orders(&self, params: GetOrdersParams) -> Result<OrdersResponse> {
        let path = "/trade-api/v2/portfolio/orders";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let mut request = self.client.http_client
            .get(format!("{}/portfolio/orders", self.client.base_url))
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

    /// Gets a single order by ID.
    pub async fn get_order(&self, order_id: &str) -> Result<OrderResponse> {
        let path = format!("/trade-api/v2/portfolio/orders/{}", order_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", &path)?;

        let response = self.client.http_client
            .get(format!("{}/portfolio/orders/{}", self.client.base_url, order_id))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Creates a new order.
    pub async fn create_order(&self, request: CreateOrderRequest) -> Result<CreateOrderResponse> {
        let path = "/trade-api/v2/portfolio/orders";

        if let Some(logger) = &self.client.logger {
            logger.debug(&format!(
                "KalshiClient::create_order | ticker: {} | side: {} | action: {} | count: {:?} | yes_price: {:?} | no_price: {:?}",
                request.ticker,
                request.side,
                request.action,
                request.count,
                request.yes_price,
                request.no_price
            ));
        }

        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", path)?;

        let url = format!("{}/portfolio/orders", self.client.base_url);
        if let Some(logger) = &self.client.logger {
            logger.debug(&format!(
                "KalshiClient::create_order | POST {} | timestamp: {}",
                url,
                auth.timestamp
            ));
        }

        let response = self.client.http_client
            .post(&url)
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .json(&request)
            .send()
            .await?;

        let status = response.status();
        if let Some(logger) = &self.client.logger {
            logger.debug(&format!(
                "KalshiClient::create_order | response status: {}",
                status
            ));
        }

        if !status.is_success() {
            let status_code = status.as_u16();
            let message = response.text().await.unwrap_or_default();
            if let Some(logger) = &self.client.logger {
                logger.debug(&format!(
                    "KalshiClient::create_order FAILED | status: {} | message: {}",
                    status_code,
                    message
                ));
            }
            return Err(KalshiError::ApiError { status: status_code, message });
        }

        let result: CreateOrderResponse = response.json().await?;
        if let Some(logger) = &self.client.logger {
            logger.debug(&format!(
                "KalshiClient::create_order SUCCESS | order_id: {} | status: {:?} | fill_count: {}",
                result.order.order_id,
                result.order.status,
                result.order.fill_count
            ));
        }

        Ok(result)
    }

    /// Cancels an order.
    pub async fn cancel_order(&self, order_id: &str) -> Result<CancelOrderResponse> {
        let path = format!("/trade-api/v2/portfolio/orders/{}", order_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "DELETE", &path)?;

        let response = self.client.http_client
            .delete(format!("{}/portfolio/orders/{}", self.client.base_url, order_id))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Batch creates multiple orders.
    pub async fn batch_create_orders(&self, request: BatchCreateOrdersRequest) -> Result<BatchCreateOrdersResponse> {
        let path = "/trade-api/v2/portfolio/orders/batched";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", path)?;

        let response = self.client.http_client
            .post(format!("{}/portfolio/orders/batched", self.client.base_url))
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

    /// Batch cancels multiple orders.
    pub async fn batch_cancel_orders(&self, request: BatchCancelOrdersRequest) -> Result<BatchCancelOrdersResponse> {
        let path = "/trade-api/v2/portfolio/orders/batched";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "DELETE", path)?;

        let response = self.client.http_client
            .delete(format!("{}/portfolio/orders/batched", self.client.base_url))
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

    /// Amends an existing order.
    pub async fn amend_order(&self, order_id: &str, request: AmendOrderRequest) -> Result<AmendOrderResponse> {
        let path = format!("/trade-api/v2/portfolio/orders/{}/amend", order_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", &path)?;

        let response = self.client.http_client
            .post(format!("{}/portfolio/orders/{}/amend", self.client.base_url, order_id))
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

    /// Decreases an order size.
    pub async fn decrease_order(&self, order_id: &str, request: DecreaseOrderRequest) -> Result<DecreaseOrderResponse> {
        let path = format!("/trade-api/v2/portfolio/orders/{}/decrease", order_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", &path)?;

        let response = self.client.http_client
            .post(format!("{}/portfolio/orders/{}/decrease", self.client.base_url, order_id))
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

    /// Gets queue positions for orders.
    pub async fn get_queue_positions(&self, params: GetQueuePositionsParams) -> Result<QueuePositionsResponse> {
        let path = "/trade-api/v2/portfolio/orders/queue_positions";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let mut request = self.client.http_client
            .get(format!("{}/portfolio/orders/queue_positions", self.client.base_url))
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

    /// Gets queue position for a single order.
    pub async fn get_order_queue_position(&self, order_id: &str) -> Result<QueuePositionResponse> {
        let path = format!("/trade-api/v2/portfolio/orders/{}/queue_position", order_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", &path)?;

        let response = self.client.http_client
            .get(format!("{}/portfolio/orders/{}/queue_position", self.client.base_url, order_id))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    // =========================================================================
    // ORDER GROUP ENDPOINTS
    // =========================================================================

    /// Lists order groups.
    pub async fn get_order_groups(&self) -> Result<OrderGroupsResponse> {
        let path = "/trade-api/v2/portfolio/order_groups";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let response = self.client.http_client
            .get(format!("{}/portfolio/order_groups", self.client.base_url))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Gets a single order group.
    pub async fn get_order_group(&self, order_group_id: &str) -> Result<OrderGroupResponse> {
        let path = format!("/trade-api/v2/portfolio/order_groups/{}", order_group_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", &path)?;

        let response = self.client.http_client
            .get(format!("{}/portfolio/order_groups/{}", self.client.base_url, order_group_id))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Creates an order group.
    pub async fn create_order_group(&self, request: CreateOrderGroupRequest) -> Result<CreateOrderGroupResponse> {
        let path = "/trade-api/v2/portfolio/order_groups/create";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", path)?;

        let response = self.client.http_client
            .post(format!("{}/portfolio/order_groups/create", self.client.base_url))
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

    /// Deletes an order group.
    pub async fn delete_order_group(&self, order_group_id: &str) -> Result<()> {
        let path = format!("/trade-api/v2/portfolio/order_groups/{}", order_group_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "DELETE", &path)?;

        let response = self.client.http_client
            .delete(format!("{}/portfolio/order_groups/{}", self.client.base_url, order_group_id))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(())
    }

    /// Resets an order group.
    pub async fn reset_order_group(&self, order_group_id: &str) -> Result<()> {
        let path = format!("/trade-api/v2/portfolio/order_groups/{}/reset", order_group_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "PUT", &path)?;

        let response = self.client.http_client
            .put(format!("{}/portfolio/order_groups/{}/reset", self.client.base_url, order_group_id))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(())
    }

    // =========================================================================
    // POSITION ENDPOINTS
    // =========================================================================

    /// Gets positions with optional filtering.
    pub async fn get_positions(&self, params: GetPositionsParams) -> Result<PositionsResponse> {
        let path = "/trade-api/v2/portfolio/positions";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let mut request = self.client.http_client
            .get(format!("{}/portfolio/positions", self.client.base_url))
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

    // =========================================================================
    // SETTLEMENT ENDPOINTS
    // =========================================================================

    /// Gets settlement history.
    pub async fn get_settlements(&self, params: GetSettlementsParams) -> Result<SettlementsResponse> {
        let path = "/trade-api/v2/portfolio/settlements";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let mut request = self.client.http_client
            .get(format!("{}/portfolio/settlements", self.client.base_url))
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

    // =========================================================================
    // FILL ENDPOINTS
    // =========================================================================

    /// Gets fill history.
    pub async fn get_fills(&self, params: GetFillsParams) -> Result<FillsResponse> {
        let path = "/trade-api/v2/portfolio/fills";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let mut request = self.client.http_client
            .get(format!("{}/portfolio/fills", self.client.base_url))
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

    // =========================================================================
    // SUBACCOUNT ENDPOINTS
    // =========================================================================

    /// Gets subaccount count.
    pub async fn get_subaccounts(&self) -> Result<SubaccountsResponse> {
        let path = "/trade-api/v2/portfolio/subaccounts";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let response = self.client.http_client
            .get(format!("{}/portfolio/subaccounts", self.client.base_url))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Creates a new subaccount.
    pub async fn create_subaccount(&self) -> Result<CreateSubaccountResponse> {
        let path = "/trade-api/v2/portfolio/subaccounts";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", path)?;

        let response = self.client.http_client
            .post(format!("{}/portfolio/subaccounts", self.client.base_url))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Gets subaccount balances.
    pub async fn get_subaccount_balances(&self) -> Result<SubaccountBalancesResponse> {
        let path = "/trade-api/v2/portfolio/subaccounts/balances";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let response = self.client.http_client
            .get(format!("{}/portfolio/subaccounts/balances", self.client.base_url))
            .header(AuthHeaders::KEY_HEADER, &auth.api_key)
            .header(AuthHeaders::TIMESTAMP_HEADER, &auth.timestamp)
            .header(AuthHeaders::SIGNATURE_HEADER, &auth.signature)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }

    /// Creates a subaccount transfer.
    pub async fn create_subaccount_transfer(&self, request: SubaccountTransferRequest) -> Result<()> {
        let path = "/trade-api/v2/portfolio/subaccounts/transfer";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", path)?;

        let response = self.client.http_client
            .post(format!("{}/portfolio/subaccounts/transfer", self.client.base_url))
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

        Ok(())
    }

    /// Gets subaccount transfer history.
    pub async fn get_subaccount_transfers(&self, params: GetSubaccountTransfersParams) -> Result<SubaccountTransfersResponse> {
        let path = "/trade-api/v2/portfolio/subaccounts/transfers";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let mut request = self.client.http_client
            .get(format!("{}/portfolio/subaccounts/transfers", self.client.base_url))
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
