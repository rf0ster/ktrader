//! Filtered logger - wraps any logger and filters by enabled log levels.

use super::config::LogConfig;
use super::level::LogLevel;
use super::traits::Logger;

/// A logger wrapper that filters messages based on enabled log levels.
///
/// Wraps any `Logger` implementation and only passes through messages
/// for levels that are enabled in the `LogConfig`.
///
/// # Example
///
/// ```ignore
/// let config = LogConfig::from_env();
/// let inner = ConsoleLogger::new();
/// let logger = FilteredLogger::new(Box::new(inner), config);
///
/// // Only logs if Debug is enabled in config
/// logger.dbug("This may or may not appear");
///
/// // Always logs (INFO is always enabled by default)
/// logger.info("This will always appear");
/// ```
pub struct FilteredLogger {
    inner: Box<dyn Logger>,
    config: LogConfig,
}

impl FilteredLogger {
    /// Create a new filtered logger wrapping the given logger.
    pub fn new(inner: Box<dyn Logger>, config: LogConfig) -> Self {
        Self { inner, config }
    }
}

impl Logger for FilteredLogger {
    fn log(&self, level: LogLevel, message: &str) {
        if self.config.is_enabled(level) {
            self.inner.log(level, message);
        }
    }
}
