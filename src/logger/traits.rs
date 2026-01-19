//! Logger trait definition - the abstraction layer for swappable loggers.

#![allow(dead_code)]

use super::level::LogLevel;

/// Trait for implementing loggers.
///
/// This abstraction allows swapping out the underlying logging implementation
/// without changing the calling code. Implement this trait to create custom
/// loggers (file logger, remote logger, etc.).
///
/// # Example
///
/// ```ignore
/// struct MyLogger;
///
/// impl Logger for MyLogger {
///     fn log(&self, level: LogLevel, message: &str) {
///         // Custom logging implementation
///     }
/// }
/// ```
///
/// The trait is also implemented for `Box<dyn Logger>` to allow wrapping
/// in `Arc` for shared ownership across threads.
pub trait Logger: Send + Sync {
    /// Core logging method - must be implemented by all loggers.
    fn log(&self, level: LogLevel, message: &str);

    /// Log a debug message.
    fn debug(&self, message: &str) {
        self.log(LogLevel::Debug, message);
    }

    /// Log a diagnostic message.
    fn diag(&self, message: &str) {
        self.log(LogLevel::Diag, message);
    }

    /// Log an info message.
    fn info(&self, message: &str) {
        self.log(LogLevel::Info, message);
    }

    /// Log a warning message.
    fn warn(&self, message: &str) {
        self.log(LogLevel::Warn, message);
    }

    /// Log an error message.
    fn error(&self, message: &str) {
        self.log(LogLevel::Error, message);
    }

    /// Log a fatal message.
    fn fatal(&self, message: &str) {
        self.log(LogLevel::Fatal, message);
    }
}

/// Blanket implementation for boxed loggers, enabling Arc wrapping.
impl Logger for Box<dyn Logger> {
    fn log(&self, level: LogLevel, message: &str) {
        (**self).log(level, message);
    }
}
