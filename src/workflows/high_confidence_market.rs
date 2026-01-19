//! High Confidence Market Workflow
//!
//! Monitors markets for high-confidence opportunities based on configuration.
//! Runs continuously in a background task and logs when new opportunities are found.
//!
//! Configuration is read from config.json under the `high_confidence_market` section:
//! - `enabled` - Whether the workflow should run
//! - `series_ticker` - The series to monitor (e.g., "KXNBAGAME")
//! - `min_yes_ask_dollars` - Minimum yes ask price to consider "high confidence"
//! - `polling_frequency_secs` - How often to check for new markets
//! - `active_only` - Whether to only consider active markets

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use crate::config::config;
use crate::filters::markets::{filter_markets, MarketsFilterParams};
use crate::kalshi::resources::market::GetMarketsParams;
use crate::kalshi::KalshiClient;
use crate::logger::Logger;

/// Runs the high confidence market workflow.
///
/// This workflow continuously polls for markets matching the configured series
/// where the yes_ask price meets the configured threshold. When a new market
/// meeting the criteria is found, it logs the discovery and tracks it to avoid
/// duplicate notifications.
///
/// The workflow will exit immediately if `enabled` is false in the configuration.
///
/// # Arguments
///
/// * `client` - Shared Kalshi API client
/// * `logger` - Shared logger instance
pub async fn run_high_confidence_market_workflow(
    client: Arc<KalshiClient>,
    logger: Arc<dyn Logger>,
) {
    let cfg = &config().high_confidence_market;

    // Check if workflow is enabled
    if !cfg.enabled {
        logger.info("High Confidence Market workflow is disabled in configuration");
        return;
    }

    logger.info(&format!(
        "High Confidence Market workflow started (series: {}, poll: {}s, min_ask: ${}, active_only: {})",
        cfg.series_ticker, cfg.polling_frequency_secs, cfg.min_yes_ask_dollars, cfg.active_only
    ));

    // Track markets we've already seen to avoid duplicate logs
    let mut seen_tickers: HashSet<String> = HashSet::new();

    loop {
        logger.debug("High Confidence Market: Checking for new opportunities...");
        match check_for_opportunities(&client, &logger, &mut seen_tickers).await {
            Ok(new_count) => {
                if new_count > 0 {
                    logger.info(&format!(
                        "High Confidence Market: Found {} new high-confidence market(s)",
                        new_count
                    ));
                }
            }
            Err(e) => {
                logger.error(&format!(
                    "High Confidence Market: Error checking markets - {}",
                    e
                ));
            }
        }

        tokio::time::sleep(Duration::from_secs(cfg.polling_frequency_secs)).await;
    }
}

/// Checks for new high-confidence market opportunities.
///
/// Returns the number of new markets found this iteration.
async fn check_for_opportunities(
    client: &KalshiClient,
    logger: &Arc<dyn Logger>,
    seen_tickers: &mut HashSet<String>,
) -> Result<usize, String> {
    let cfg = &config().high_confidence_market;

    // Fetch markets from the API for the configured series
    let api_params = GetMarketsParams::new().series_ticker(&cfg.series_ticker);
    let response = client
        .market()
        .get_markets(api_params)
        .await
        .map_err(|e| format!("{:?}", e))?;

    // Apply business logic filter based on configuration
    let mut filter_params = MarketsFilterParams::new()
        .min_yes_ask_dollars(cfg.min_yes_ask_dollars);

    if cfg.active_only {
        filter_params = filter_params.active_only(true);
    }

    let markets = filter_markets(response.markets, filter_params);

    let mut new_count = 0;

    for market in markets {
        if seen_tickers.contains(&market.ticker) {
            continue;
        }

        // New high-confidence market found
        logger.info(&format!(
            "HIGH CONFIDENCE MARKET FOUND | series: {} | ticker: {} | yes_ask: ${} | status: {:?} | title: {}",
            cfg.series_ticker, market.ticker, market.yes_ask_dollars, market.status, market.title
        ));

        seen_tickers.insert(market.ticker);
        new_count += 1;
    }

    Ok(new_count)
}
