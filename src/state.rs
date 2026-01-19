//! Application state shared across all route handlers.

use std::sync::Arc;

use crate::kalshi::KalshiClient;
use crate::logger::Logger;

/// Shared application state available to all route handlers.
#[derive(Clone)]
pub struct AppState {
    pub kalshi_client: Arc<KalshiClient>,
    pub logger: Arc<dyn Logger>,
}

impl AppState {
    pub fn new(kalshi_client: KalshiClient, logger: Arc<dyn Logger>) -> Self {
        Self {
            kalshi_client: Arc::new(kalshi_client),
            logger,
        }
    }
}
