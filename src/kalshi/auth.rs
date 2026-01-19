//! Authentication utilities for the Kalshi API.
//!
//! Kalshi uses a custom authentication scheme with RSA-PSS signatures.

use base64::Engine;
use rsa::{
    pkcs1::DecodeRsaPrivateKey,
    pss::{BlindedSigningKey, Signature},
    signature::{RandomizedSigner, SignatureEncoding},
    RsaPrivateKey,
};
use sha2::Sha256;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::kalshi::error::{KalshiError, Result};

/// Headers required for authenticated Kalshi API requests.
///
/// Kalshi uses a custom authentication scheme with three headers:
/// 1. `KALSHI-ACCESS-KEY` - Your API key ID
/// 2. `KALSHI-ACCESS-TIMESTAMP` - Current Unix timestamp in milliseconds
/// 3. `KALSHI-ACCESS-SIGNATURE` - RSA-PSS signature proving you own the private key
#[derive(Debug, Clone)]
pub struct AuthHeaders {
    /// The API key ID
    pub api_key: String,
    /// Unix timestamp in milliseconds
    pub timestamp: String,
    /// Base64-encoded RSA-PSS signature
    pub signature: String,
}

impl AuthHeaders {
    pub const KEY_HEADER: &'static str = "KALSHI-ACCESS-KEY";
    pub const TIMESTAMP_HEADER: &'static str = "KALSHI-ACCESS-TIMESTAMP";
    pub const SIGNATURE_HEADER: &'static str = "KALSHI-ACCESS-SIGNATURE";
}

/// Creates authentication headers for a Kalshi API request.
///
/// # Arguments
///
/// * `api_key` - The API key ID
/// * `rsa_key_path` - Path to the RSA private key file
/// * `method` - HTTP method (e.g., "GET", "POST")
/// * `path` - API path without query parameters
pub fn create_auth_headers(
    api_key: &str,
    rsa_key_path: &Path,
    method: &str,
    path: &str,
) -> Result<AuthHeaders> {
    // Strip query parameters from path if present
    let path_without_query = path.split('?').next().unwrap_or(path);

    // Get current timestamp in milliseconds
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("System clock is before Unix epoch")
        .as_millis()
        .to_string();

    // Create the message to sign: {timestamp}{method}{path}
    let message = format!("{}{}{}", timestamp, method, path_without_query);

    // Read and parse the RSA private key
    let key_pem = std::fs::read_to_string(rsa_key_path)?;
    let private_key = RsaPrivateKey::from_pkcs1_pem(&key_pem)
        .map_err(|e| KalshiError::RsaError(format!("Failed to parse private key: {}", e)))?;

    // Create a signing key for RSA-PSS with SHA256
    let signing_key: BlindedSigningKey<Sha256> = BlindedSigningKey::new(private_key);

    // Sign the message
    let mut rng = rand::thread_rng();
    let signature: Signature = signing_key.sign_with_rng(&mut rng, message.as_bytes());

    // Encode the signature as base64
    let signature_b64 = base64::engine::general_purpose::STANDARD.encode(signature.to_vec());

    Ok(AuthHeaders {
        api_key: api_key.to_string(),
        timestamp,
        signature: signature_b64,
    })
}
