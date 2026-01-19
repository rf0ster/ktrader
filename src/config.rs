//! Application configuration loaded from config.json.
//!
//! The configuration is loaded once at application startup and made available
//! globally via the `config()` function.
//!
//! # Usage
//!
//! ```ignore
//! use crate::config::config;
//!
//! let cfg = config();
//! let workflow_cfg = &cfg.high_confidence_market;
//! println!("Monitoring series: {}", workflow_cfg.series_ticker);
//! println!("Min yes ask: ${}", workflow_cfg.min_yes_ask_dollars);
//! ```

use std::fs;
use std::sync::OnceLock;

use serde::Deserialize;

/// Global configuration instance.
static CONFIG: OnceLock<Config> = OnceLock::new();

/// Application configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    /// High confidence market workflow configuration.
    pub high_confidence_market: HighConfidenceMarketConfig,
}

/// Configuration for the high confidence market workflow.
#[derive(Debug, Clone, Deserialize)]
pub struct HighConfidenceMarketConfig {
    /// Whether the workflow is enabled.
    pub enabled: bool,

    /// Series ticker to monitor (e.g., "KXNBAGAME").
    pub series_ticker: String,

    /// Minimum yes ask price in dollars for high-confidence detection.
    pub min_yes_ask_dollars: f64,

    /// Polling frequency in seconds.
    pub polling_frequency_secs: u64,

    /// Only include active markets.
    pub active_only: bool,
}

/// Loads the configuration from config.json.
///
/// This function should be called once at application startup.
/// Subsequent calls will return the already-loaded configuration.
///
/// # Panics
///
/// Panics if the config file cannot be read or parsed.
pub fn load_config() {
    let config_str = fs::read_to_string("./config.json")
        .expect("Failed to read config.json - ensure it exists in the current directory");

    let config: Config = serde_json::from_str(&config_str)
        .expect("Failed to parse config.json - check JSON syntax");

    CONFIG
        .set(config)
        .expect("Config already loaded - load_config should only be called once");
}

/// Returns a reference to the global configuration.
///
/// # Panics
///
/// Panics if `load_config()` has not been called yet.
pub fn config() -> &'static Config {
    CONFIG
        .get()
        .expect("Config not loaded - call load_config() first")
}
