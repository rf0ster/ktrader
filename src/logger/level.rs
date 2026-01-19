//! Log level definitions with aligned 4-character prefixes.

use std::fmt;

/// Log levels supported by the logging system.
///
/// Each level has a 4-character string representation to ensure
/// aligned output in log files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    /// Debug level - detailed information for debugging
    Debug,
    /// Diagnostic level - system diagnostic information
    Diag,
    /// Info level - general informational messages
    Info,
    /// Warn level - warning conditions
    Warn,
    /// Error level - error conditions
    Error,
    /// Fatal level - critical errors that may cause termination
    Fatal,
}

impl LogLevel {
    /// Returns a 4-character aligned string representation of the log level.
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Debug => "DBUG",
            LogLevel::Diag => "DIAG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERRO",
            LogLevel::Fatal => "FATL",
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
