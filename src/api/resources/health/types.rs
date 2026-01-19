//! Health check types.

use serde::Serialize;

/// Health status of the application.
#[derive(Debug, Serialize)]
pub struct HealthStatus {
    /// Whether the application is healthy.
    pub healthy: bool,
    /// Application version.
    pub version: &'static str,
    /// Current server timestamp (Unix milliseconds).
    pub timestamp: u128,
    /// Kalshi API connectivity status.
    pub kalshi_api: ServiceStatus,
}

/// Status of an external service dependency.
#[derive(Debug, Serialize)]
pub struct ServiceStatus {
    /// Whether the service is reachable.
    pub connected: bool,
    /// Optional status message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}
