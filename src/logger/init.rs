//! Logger initialization based on environment variables.

use std::env;

use super::config::LogConfig;
use super::console::ConsoleLogger;
use super::file::FileLogger;
use super::filtered::FilteredLogger;
use super::traits::Logger;

/// Environment variable name for logger target (file or console).
const ENV_LOG_TARGET: &str = "KTRADE_LOG";

/// Initialize the logger based on environment variables.
///
/// ## Environment Variables
///
/// ### `KTRADE_LOG` - Logger target
/// - `FILE` or `file` -> FileLogger (writes to ./ktrader.log)
/// - `CONSOLE` or `console` -> ConsoleLogger (writes to stdout)
/// - Default/unset -> FileLogger
///
/// ### `KTRADE_LOG_LVL` - Additional log levels to enable
/// - By default: INFO, WARN, ERRO, FATL are always enabled
/// - `DEBUG` or `DBUG` -> enables debug logging
/// - `DIAG` -> enables diagnostic logging
/// - `DEBUG|DIAG` -> enables both (use `|` to combine)
///
/// # Example
///
/// ```ignore
/// // KTRADE_LOG=console KTRADE_LOG_LVL=DEBUG|DIAG
/// let logger = init_logger();
/// logger.info("Always logged");
/// logger.dbug("Only if DEBUG enabled");
/// logger.diag("Only if DIAG enabled");
/// ```
///
/// # Panics
///
/// Panics if FileLogger fails to create the log file.
pub fn init_logger() -> Box<dyn Logger> {
    // Parse log level configuration from env
    let config = LogConfig::from_env();

    // Determine logger target from env
    let log_target = env::var(ENV_LOG_TARGET)
        .unwrap_or_else(|_| "file".to_string())
        .to_lowercase();

    // Create the inner logger based on target
    let inner: Box<dyn Logger> = match log_target.as_str() {
        "console" => Box::new(ConsoleLogger::new()),
        _ => Box::new(FileLogger::new().expect("Failed to create file logger")),
    };

    // Wrap with filtered logger to respect enabled levels
    Box::new(FilteredLogger::new(inner, config))
}
