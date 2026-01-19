//! Error types for the Kalshi API client.

use thiserror::Error;

/// Errors that can occur when interacting with the Kalshi API.
#[derive(Error, Debug)]
pub enum KalshiError {
    /// HTTP request failed (network error, timeout, etc.)
    #[error("HTTP request failed: {0}")]
    RequestError(#[from] reqwest::Error),

    /// API returned an error response
    #[error("API error ({status}): {message}")]
    ApiError { status: u16, message: String },

    /// File I/O error (reading API key, RSA key, etc.)
    #[error("File I/O error: {0}")]
    IoError(#[from] std::io::Error),

    /// RSA key parsing or signing error
    #[error("RSA error: {0}")]
    RsaError(String),
}

/// Result type alias for Kalshi operations.
pub type Result<T> = std::result::Result<T, KalshiError>;
