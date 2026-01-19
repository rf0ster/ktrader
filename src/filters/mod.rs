//! Filters module - convenience functions for common Kalshi API queries.
//!
//! Filters call the underlying Kalshi API client with specific parameters
//! and return custom types with only the required data.

pub mod markets;

pub use markets::{filter_markets, FilteredMarket, MarketsFilterParams};
