//! File logger implementation - logs to ./ktrader.log with timestamps.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::Mutex;

use chrono::Local;

use super::level::LogLevel;
use super::traits::Logger;

/// Log file path.
const LOG_FILE_PATH: &str = "./ktrader.log";

/// A logger that writes to a file.
///
/// Output format: `[YYYY-MM-DD HH:MM:SS] [LEVEL] message`
///
/// Logs are appended to `./ktrader.log`. The file is created if it doesn't exist.
///
/// # Example
///
/// ```ignore
/// let logger = FileLogger::new().expect("Failed to create file logger");
/// logger.info("Server started");
/// // Appends: [2024-01-15 10:30:45] [INFO] Server started
/// ```
pub struct FileLogger {
    file: Mutex<File>,
}

impl FileLogger {
    /// Create a new file logger.
    ///
    /// Opens (or creates) the log file in append mode.
    pub fn new() -> std::io::Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(LOG_FILE_PATH)?;

        Ok(Self {
            file: Mutex::new(file),
        })
    }
}

impl Logger for FileLogger {
    fn log(&self, level: LogLevel, message: &str) {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
        let line = format!("[{}] [{}] {}\n", timestamp, level, message);

        if let Ok(mut file) = self.file.lock() {
            let _ = file.write_all(line.as_bytes());
            let _ = file.flush();
        }
    }
}
