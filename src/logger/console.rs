//! Console logger implementation - logs to stdout with timestamps.

use chrono::Local;

use super::level::LogLevel;
use super::traits::Logger;

/// A logger that writes to the console (stdout).
///
/// Output format: `[YYYY-MM-DD HH:MM:SS] [LEVEL] message`
///
/// # Example
///
/// ```ignore
/// let logger = ConsoleLogger::new();
/// logger.info("Server started");
/// // Output: [2024-01-15 10:30:45] [INFO] Server started
/// ```
#[derive(Debug, Default)]
pub struct ConsoleLogger;

impl ConsoleLogger {
    /// Create a new console logger.
    pub fn new() -> Self {
        Self
    }
}

impl Logger for ConsoleLogger {
    fn log(&self, level: LogLevel, message: &str) {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
        println!("[{}] [{}] {}", timestamp, level, message);
    }
}
