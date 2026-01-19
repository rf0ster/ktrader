//! Communications resource for the Kalshi API.
//!
//! This module provides access to RFQ and quote endpoints:
//! - GET /communications/id - Get user's communications ID
//! - GET /communications/rfqs - List RFQs
//! - POST /communications/rfqs - Create RFQ
//! - GET /communications/rfqs/{rfq_id} - Get single RFQ
//! - DELETE /communications/rfqs/{rfq_id} - Delete RFQ
//! - GET /communications/quotes - List quotes
//! - POST /communications/quotes - Create quote
//! - GET /communications/quotes/{quote_id} - Get single quote
//! - DELETE /communications/quotes/{quote_id} - Delete quote
//! - PUT /communications/quotes/{quote_id}/accept - Accept quote
//! - PUT /communications/quotes/{quote_id}/confirm - Confirm quote

pub mod types;

pub use types::*;

use crate::kalshi::auth::{create_auth_headers, AuthHeaders};
use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for communications-related API operations.
///
/// Obtain this via `KalshiClient::communications()`.
pub struct CommunicationsResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> CommunicationsResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    // =========================================================================
    // COMMUNICATIONS ID
    // =========================================================================

    /// Gets the communications ID of the logged-in user.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let id = client.communications().get_communications_id().await?;
    /// println!("Communications ID: {}", id.communications_id);
    /// ```
    pub async fn get_communications_id(&self) -> Result<CommunicationsIdResponse> {
        let path = "/trade-api/v2/communications/id";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let response = self.client.http_client
            .get(format!("{}/communications/id", self.client.base_url))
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
    // RFQ ENDPOINTS
    // =========================================================================

    /// Lists RFQs with optional filtering.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetRfqsParams::new()
    ///     .status("open")
    ///     .limit(50);
    /// let rfqs = client.communications().get_rfqs(params).await?;
    /// for rfq in rfqs.rfqs {
    ///     println!("{}: {}", rfq.id, rfq.market_ticker);
    /// }
    /// ```
    pub async fn get_rfqs(&self, params: GetRfqsParams) -> Result<RfqsResponse> {
        let path = "/trade-api/v2/communications/rfqs";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let mut request = self.client.http_client
            .get(format!("{}/communications/rfqs", self.client.base_url))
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

    /// Creates a new RFQ.
    ///
    /// You can have a maximum of 100 open RFQs at a time.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let request = CreateRfqRequest::new("MARKET-TICKER", true)
    ///     .contracts(100);
    /// let rfq = client.communications().create_rfq(request).await?;
    /// println!("Created RFQ: {}", rfq.id);
    /// ```
    pub async fn create_rfq(&self, request: CreateRfqRequest) -> Result<CreateRfqResponse> {
        let path = "/trade-api/v2/communications/rfqs";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", path)?;

        let response = self.client.http_client
            .post(format!("{}/communications/rfqs", self.client.base_url))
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

    /// Gets a single RFQ by ID.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let rfq = client.communications().get_rfq("rfq-123").await?;
    /// println!("RFQ: {} - {}", rfq.rfq.id, rfq.rfq.status);
    /// ```
    pub async fn get_rfq(&self, rfq_id: &str) -> Result<RfqResponse> {
        let path = format!("/trade-api/v2/communications/rfqs/{}", rfq_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", &path)?;

        let response = self.client.http_client
            .get(format!("{}/communications/rfqs/{}", self.client.base_url, rfq_id))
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

    /// Deletes an RFQ.
    ///
    /// # Example
    ///
    /// ```ignore
    /// client.communications().delete_rfq("rfq-123").await?;
    /// ```
    pub async fn delete_rfq(&self, rfq_id: &str) -> Result<()> {
        let path = format!("/trade-api/v2/communications/rfqs/{}", rfq_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "DELETE", &path)?;

        let response = self.client.http_client
            .delete(format!("{}/communications/rfqs/{}", self.client.base_url, rfq_id))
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
    // QUOTE ENDPOINTS
    // =========================================================================

    /// Lists quotes with optional filtering.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetQuotesParams::new()
    ///     .status("open")
    ///     .limit(100);
    /// let quotes = client.communications().get_quotes(params).await?;
    /// for quote in quotes.quotes {
    ///     println!("{}: {}", quote.id, quote.market_ticker);
    /// }
    /// ```
    pub async fn get_quotes(&self, params: GetQuotesParams) -> Result<QuotesResponse> {
        let path = "/trade-api/v2/communications/quotes";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let mut request = self.client.http_client
            .get(format!("{}/communications/quotes", self.client.base_url))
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

    /// Creates a new quote in response to an RFQ.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let request = CreateQuoteRequest::new("rfq-123", "0.50", "0.50", true);
    /// let quote = client.communications().create_quote(request).await?;
    /// println!("Created quote: {}", quote.id);
    /// ```
    pub async fn create_quote(&self, request: CreateQuoteRequest) -> Result<CreateQuoteResponse> {
        let path = "/trade-api/v2/communications/quotes";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", path)?;

        let response = self.client.http_client
            .post(format!("{}/communications/quotes", self.client.base_url))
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

    /// Gets a single quote by ID.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let quote = client.communications().get_quote("quote-123").await?;
    /// println!("Quote: {} - {}", quote.quote.id, quote.quote.status);
    /// ```
    pub async fn get_quote(&self, quote_id: &str) -> Result<QuoteResponse> {
        let path = format!("/trade-api/v2/communications/quotes/{}", quote_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", &path)?;

        let response = self.client.http_client
            .get(format!("{}/communications/quotes/{}", self.client.base_url, quote_id))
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

    /// Deletes a quote.
    ///
    /// # Example
    ///
    /// ```ignore
    /// client.communications().delete_quote("quote-123").await?;
    /// ```
    pub async fn delete_quote(&self, quote_id: &str) -> Result<()> {
        let path = format!("/trade-api/v2/communications/quotes/{}", quote_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "DELETE", &path)?;

        let response = self.client.http_client
            .delete(format!("{}/communications/quotes/{}", self.client.base_url, quote_id))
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

    /// Accepts a quote.
    ///
    /// This will require the quoter to confirm.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let request = AcceptQuoteRequest::new(QuoteSide::Yes);
    /// client.communications().accept_quote("quote-123", request).await?;
    /// ```
    pub async fn accept_quote(&self, quote_id: &str, request: AcceptQuoteRequest) -> Result<()> {
        let path = format!("/trade-api/v2/communications/quotes/{}/accept", quote_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "PUT", &path)?;

        let response = self.client.http_client
            .put(format!("{}/communications/quotes/{}/accept", self.client.base_url, quote_id))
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

    /// Confirms a quote.
    ///
    /// This will start a timer for order execution.
    ///
    /// # Example
    ///
    /// ```ignore
    /// client.communications().confirm_quote("quote-123").await?;
    /// ```
    pub async fn confirm_quote(&self, quote_id: &str) -> Result<()> {
        let path = format!("/trade-api/v2/communications/quotes/{}/confirm", quote_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "PUT", &path)?;

        let response = self.client.http_client
            .put(format!("{}/communications/quotes/{}/confirm", self.client.base_url, quote_id))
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
}
