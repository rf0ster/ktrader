//! HTTP route handlers for the Kalshi Trader API.
//!
//! This module contains all web-layer concerns including:
//! - Route handler functions
//! - Request/response types specific to the HTTP API
//! - Query parameter structs

pub mod events;
pub mod exchange;
pub mod filters;
pub mod market;
pub mod portfolio;
pub mod series;

// Re-export handlers for convenient access in main.rs
pub use events::get_events;
pub use exchange::get_exchange_status;
pub use filters::get_filtered_markets;
pub use market::get_markets;
pub use portfolio::get_portfolio_balance;
pub use series::get_series;
