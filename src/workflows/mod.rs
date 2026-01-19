//! Workflows module - background business logic processes.
//!
//! Each workflow runs in a separate tokio task and performs
//! specific business operations independently of the HTTP layer.

mod high_confidence_market;

pub use high_confidence_market::run_high_confidence_market_workflow;
