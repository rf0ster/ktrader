//! Health check resource.
//!
//! Provides health status information about the application:
//! - GET /health

mod types;

pub use types::{HealthStatus, ServiceStatus};

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::state::AppState;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Handler for GET /health
///
/// Returns health status of the application including connectivity to external services.
pub async fn get_health(
    State(state): State<AppState>,
) -> Result<Json<HealthStatus>, (StatusCode, String)> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);

    // Check Kalshi API connectivity by hitting the exchange status endpoint
    let kalshi_status = match state.kalshi_client.exchange().get_status().await {
        Ok(_) => ServiceStatus {
            connected: true,
            message: None,
        },
        Err(e) => ServiceStatus {
            connected: false,
            message: Some(format!("{}", e)),
        },
    };

    let healthy = kalshi_status.connected;

    let status = HealthStatus {
        healthy,
        version: VERSION,
        timestamp,
        kalshi_api: kalshi_status,
    };

    Ok(Json(status))
}

/// Creates a router for health endpoints.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(get_health))
}
