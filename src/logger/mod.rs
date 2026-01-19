//! Logging abstraction layer.
//!
//! Provides a trait-based logging system that allows swapping out
//! the underlying logger implementation.
//!
//! # Initialization
//!
//! Use `init_logger()` to create a logger based on environment variables:
//!
//! ## Environment Variables
//!
//! - `KTRADE_LOG` - Logger target: `console` or `file` (default: file)
//! - `KTRADE_LOG_LVL` - Additional levels to enable: `DEBUG`, `DIAG`, or `DEBUG|DIAG`
//!
//! ## Default Enabled Levels
//!
//! INFO, WARN, ERRO, and FATL are always enabled by default.
//! Use `KTRADE_LOG_LVL` to enable DEBUG and/or DIAG.
//!
//! ```ignore
//! use crate::logger::{init_logger, Logger};
//!
//! // KTRADE_LOG=console KTRADE_LOG_LVL=DEBUG|DIAG
//! let logger = init_logger();
//! logger.info("Always logged");
//! logger.dbug("Only if DEBUG enabled");
//! logger.diag("Only if DIAG enabled");
//! ```

mod config;
mod console;
mod file;
mod filtered;
mod init;
mod level;
mod traits;

// Public API exports - may not all be used internally but are part of the library interface
#[allow(unused_imports)]
pub use config::LogConfig;
#[allow(unused_imports)]
pub use console::ConsoleLogger;
#[allow(unused_imports)]
pub use file::FileLogger;
#[allow(unused_imports)]
pub use filtered::FilteredLogger;
pub use init::init_logger;
#[allow(unused_imports)]
pub use level::LogLevel;
#[allow(unused_imports)]
pub use traits::Logger;
