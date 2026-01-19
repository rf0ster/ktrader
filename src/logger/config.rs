//! Logger configuration - parses KTRADE_LOG_LVL to determine enabled log levels.

use std::collections::HashSet;
use std::env;

use super::level::LogLevel;

/// Environment variable name for log level configuration.
const ENV_VAR_NAME: &str = "KTRADE_LOG_LVL";

/// Configuration for which log levels are enabled.
///
/// By default, INFO, WARN, ERRO, and FATL are always enabled.
/// DEBUG and DIAG can be enabled via the `KTRADE_LOG_LVL` environment variable.
///
/// # Environment Variable Format
///
/// - `DEBUG` - enables debug logging
/// - `DIAG` - enables diagnostic logging
/// - `DEBUG|DIAG` or `DIAG|DEBUG` - enables both
///
/// # Example
///
/// ```ignore
/// // KTRADE_LOG_LVL=DEBUG|DIAG
/// let config = LogConfig::from_env();
/// assert!(config.is_enabled(LogLevel::Debug));
/// assert!(config.is_enabled(LogLevel::Diag));
/// assert!(config.is_enabled(LogLevel::Info)); // always on
/// ```
#[derive(Debug, Clone)]
pub struct LogConfig {
    enabled_levels: HashSet<LogLevel>,
}

impl LogConfig {
    /// Create a new LogConfig with default levels (INFO, WARN, ERRO, FATL).
    pub fn new() -> Self {
        let mut enabled_levels = HashSet::new();
        // Default levels always enabled
        enabled_levels.insert(LogLevel::Info);
        enabled_levels.insert(LogLevel::Warn);
        enabled_levels.insert(LogLevel::Error);
        enabled_levels.insert(LogLevel::Fatal);
        Self { enabled_levels }
    }

    /// Create a LogConfig from the `KTRADE_LOG_LVL` environment variable.
    ///
    /// Parses the env var and enables additional levels (DEBUG, DIAG) as specified.
    pub fn from_env() -> Self {
        let mut config = Self::new();

        if let Ok(levels_str) = env::var(ENV_VAR_NAME) {
            for level in levels_str.split('|') {
                match level.trim().to_uppercase().as_str() {
                    "DEBUG" | "DBUG" => {
                        config.enabled_levels.insert(LogLevel::Debug);
                    }
                    "DIAG" => {
                        config.enabled_levels.insert(LogLevel::Diag);
                    }
                    _ => {} // Ignore unknown levels
                }
            }
        }

        config
    }

    /// Check if a log level is enabled.
    pub fn is_enabled(&self, level: LogLevel) -> bool {
        self.enabled_levels.contains(&level)
    }

    /// Enable a specific log level.
    #[allow(dead_code)]
    pub fn enable(&mut self, level: LogLevel) {
        self.enabled_levels.insert(level);
    }

    /// Disable a specific log level.
    #[allow(dead_code)]
    pub fn disable(&mut self, level: LogLevel) {
        self.enabled_levels.remove(&level);
    }
}

impl Default for LogConfig {
    fn default() -> Self {
        Self::new()
    }
}
