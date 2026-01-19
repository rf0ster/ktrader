//! API Keys resource for the Kalshi API.
//!
//! This module provides access to API key management endpoints:
//! - GET /api_keys - List API keys
//! - POST /api_keys - Create API key with user-provided public key
//! - POST /api_keys/generate - Generate API key with auto-created key pair
//! - DELETE /api_keys/{api_key} - Delete API key

#![allow(dead_code)]

pub mod types;

pub use types::*;

use crate::kalshi::auth::{create_auth_headers, AuthHeaders};
use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for API key-related operations.
///
/// Obtain this via `KalshiClient::api_keys()`.
pub struct ApiKeysResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> ApiKeysResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Lists all API keys associated with the authenticated user.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let keys = client.api_keys().get_api_keys().await?;
    /// for key in keys.api_keys {
    ///     println!("{}: {}", key.api_key_id, key.name);
    /// }
    /// ```
    pub async fn get_api_keys(&self) -> Result<ApiKeysResponse> {
        let path = "/trade-api/v2/api_keys";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "GET", path)?;

        let response = self.client.http_client
            .get(format!("{}/api_keys", self.client.base_url))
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

    /// Creates a new API key with a user-provided public key.
    ///
    /// This endpoint is for users with Premier or Market Maker API usage levels.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let request = CreateApiKeyRequest::new("My Key", "-----BEGIN PUBLIC KEY-----...");
    /// let result = client.api_keys().create_api_key(request).await?;
    /// println!("Created key: {}", result.api_key_id);
    /// ```
    pub async fn create_api_key(&self, request: CreateApiKeyRequest) -> Result<CreateApiKeyResponse> {
        let path = "/trade-api/v2/api_keys";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", path)?;

        let response = self.client.http_client
            .post(format!("{}/api_keys", self.client.base_url))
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

    /// Generates a new API key with an automatically created key pair.
    ///
    /// The private key is returned once and must be stored securely.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let request = GenerateApiKeyRequest::new("My Auto Key");
    /// let result = client.api_keys().generate_api_key(request).await?;
    /// println!("Key ID: {}", result.api_key_id);
    /// // Store result.private_key securely!
    /// ```
    pub async fn generate_api_key(&self, request: GenerateApiKeyRequest) -> Result<GenerateApiKeyResponse> {
        let path = "/trade-api/v2/api_keys/generate";
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "POST", path)?;

        let response = self.client.http_client
            .post(format!("{}/api_keys/generate", self.client.base_url))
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

    /// Deletes an API key permanently.
    ///
    /// Once deleted, the key can no longer be used for authentication.
    ///
    /// # Example
    ///
    /// ```ignore
    /// client.api_keys().delete_api_key("key-id-123").await?;
    /// ```
    pub async fn delete_api_key(&self, api_key_id: &str) -> Result<()> {
        let path = format!("/trade-api/v2/api_keys/{}", api_key_id);
        let auth = create_auth_headers(&self.client.api_key, &self.client.rsa_key_path, "DELETE", &path)?;

        let response = self.client.http_client
            .delete(format!("{}/api_keys/{}", self.client.base_url, api_key_id))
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
