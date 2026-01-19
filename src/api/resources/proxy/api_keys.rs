//! Proxy handlers for Kalshi API Keys endpoints.
//!
//! This module provides a 1-1 proxy to the Kalshi API Keys API:
//! - GET /api_keys - List API keys
//! - POST /api_keys - Create API key with user-provided public key
//! - POST /api_keys/generate - Generate API key with auto-created key pair
//! - DELETE /api_keys/{api_key} - Delete API key

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};

use crate::kalshi::resources::api_keys::{
    ApiKeysResponse, CreateApiKeyRequest, CreateApiKeyResponse, GenerateApiKeyRequest,
    GenerateApiKeyResponse,
};
use crate::state::AppState;

// =============================================================================
// HANDLERS
// =============================================================================

/// Handler for GET /api_keys
///
/// Returns a list of all API keys associated with the authenticated user.
pub async fn get_api_keys(
    State(state): State<AppState>,
) -> Result<Json<ApiKeysResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .api_keys()
        .get_api_keys()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for POST /api_keys
///
/// Creates a new API key with a user-provided public key.
/// This endpoint is for users with Premier or Market Maker API usage levels.
pub async fn create_api_key(
    State(state): State<AppState>,
    Json(request): Json<CreateApiKeyRequest>,
) -> Result<Json<CreateApiKeyResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .api_keys()
        .create_api_key(request)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for POST /api_keys/generate
///
/// Generates a new API key with an automatically created key pair.
/// The private key is returned once and must be stored securely.
pub async fn generate_api_key(
    State(state): State<AppState>,
    Json(request): Json<GenerateApiKeyRequest>,
) -> Result<Json<GenerateApiKeyResponse>, (StatusCode, String)> {
    state
        .kalshi_client
        .api_keys()
        .generate_api_key(request)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

/// Handler for DELETE /api_keys/{api_key}
///
/// Deletes an API key permanently.
/// Once deleted, the key can no longer be used for authentication.
pub async fn delete_api_key(
    State(state): State<AppState>,
    Path(api_key_id): Path<String>,
) -> Result<StatusCode, (StatusCode, String)> {
    state
        .kalshi_client
        .api_keys()
        .delete_api_key(&api_key_id)
        .await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Kalshi API error: {}", e)))
}

// =============================================================================
// ROUTER
// =============================================================================

/// Creates a router for API keys proxy endpoints.
///
/// Mounts the following routes:
/// - GET / - List API keys
/// - POST / - Create API key with user-provided public key
/// - POST /generate - Generate API key with auto-created key pair
/// - DELETE /{api_key} - Delete API key
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_api_keys).post(create_api_key))
        .route("/generate", post(generate_api_key))
        .route("/{api_key}", delete(delete_api_key))
}
