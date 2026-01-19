//! Request and response types for the API Keys resource.

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// An API key.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    /// Unique identifier for the API key
    pub api_key_id: String,

    /// User-provided name for the API key
    pub name: String,

    /// List of scopes granted to this API key
    pub scopes: Vec<String>,
}

/// Response from GET /api_keys
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeysResponse {
    /// List of all API keys associated with the user
    pub api_keys: Vec<ApiKey>,
}

/// Response from POST /api_keys
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateApiKeyResponse {
    /// Unique identifier for the newly created API key
    pub api_key_id: String,
}

/// Response from POST /api_keys/generate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateApiKeyResponse {
    /// Unique identifier for the newly generated API key
    pub api_key_id: String,

    /// RSA private key in PEM format - must be stored securely
    pub private_key: String,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Request to create an API key with user-provided public key.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateApiKeyRequest {
    /// Name for the API key
    pub name: String,

    /// RSA public key in PEM format
    pub public_key: String,

    /// List of scopes to grant to the API key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
}

impl CreateApiKeyRequest {
    /// Creates a new request to create an API key.
    pub fn new(name: impl Into<String>, public_key: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            public_key: public_key.into(),
            scopes: None,
        }
    }

    /// Sets the scopes for the API key.
    pub fn scopes(mut self, scopes: Vec<String>) -> Self {
        self.scopes = Some(scopes);
        self
    }
}

/// Request to generate an API key with auto-generated key pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateApiKeyRequest {
    /// Name for the API key
    pub name: String,

    /// List of scopes to grant to the API key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
}

impl GenerateApiKeyRequest {
    /// Creates a new request to generate an API key.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            scopes: None,
        }
    }

    /// Sets the scopes for the API key.
    pub fn scopes(mut self, scopes: Vec<String>) -> Self {
        self.scopes = Some(scopes);
        self
    }
}
