//! Application state shared across all route handlers.

use std::sync::Arc;

use crate::kalshi::KalshiClient;

/// Shared application state available to all route handlers.
#[derive(Clone)]
pub struct AppState {
    pub kalshi_client: Arc<KalshiClient>,
}

impl AppState {
    pub fn new(kalshi_client: KalshiClient) -> Self {
        Self {
            kalshi_client: Arc::new(kalshi_client),
        }
    }
}
