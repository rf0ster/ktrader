#![allow(dead_code)]

//! Kalshi API Client
//!
//! This module provides a client for interacting with the Kalshi prediction
//! market API. Kalshi is a regulated exchange for trading on event outcomes.
//!
//! # Architecture
//!
//! The client is organized by REST resources:
//! - `client` - The main `KalshiClient` struct
//! - `resources/portfolio` - Portfolio endpoints (balance, positions, etc.)
//! - `resources/exchange` - Exchange endpoints (status, etc.)
//!
//! # Example
//!
//! ```ignore
//! use kalshi::{KalshiClient, PortfolioBalance, ExchangeStatus};
//!
//! let client = KalshiClient::new()?;
//!
//! // Get portfolio balance (authenticated)
//! let balance = client.portfolio().get_balance().await?;
//!
//! // Get exchange status (public)
//! let status = client.exchange().get_status().await?;
//! ```

pub mod auth;
pub mod client;
pub mod error;
pub mod resources;

// Re-export commonly used types for convenience
pub use client::KalshiClient;
#[allow(unused_imports)]
pub use error::{KalshiError, Result};
#[allow(unused_imports)]
pub use resources::events::{Event, EventsResponse};
pub use resources::exchange::{
    AnnouncementsResponse, ExchangeStatus, FeeChangesResponse, GetFeeChangesParams,
    ScheduleResponse, UserDataTimestampResponse,
};
pub use resources::portfolio::PortfolioBalance;
