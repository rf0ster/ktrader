//! Filters module - convenience functions for common Kalshi API queries.
//!
//! Filters call the underlying Kalshi API client with specific parameters
//! and return custom types with only the required data.

pub mod nba_games;

pub use nba_games::{nba_games, NbaGame, NbaGamesParams};
