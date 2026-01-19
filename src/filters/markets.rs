//! Markets filter - filters markets based on business criteria.
//!
//! This module provides pure filtering functions that operate on market data
//! already fetched from the Kalshi API. The caller is responsible for fetching
//! the markets first, then passing them to these filters.

use serde::Serialize;

use crate::kalshi::resources::market::{Market, MarketLifecycleStatus};

/// Filtered market data returned by the markets filter.
#[derive(Debug, Clone, Serialize)]
pub struct FilteredMarket {
    /// Market ticker
    pub ticker: String,
    /// Event ticker this market belongs to
    pub event_ticker: String,
    /// Market title
    pub title: String,
    /// Yes bid price in dollars
    pub yes_bid_dollars: String,
    /// Yes ask price in dollars
    pub yes_ask_dollars: String,
    /// Market status
    pub status: MarketLifecycleStatus,
}

/// Filter parameters for markets.
#[derive(Debug, Default)]
pub struct MarketsFilterParams {
    /// Minimum yes ask price in dollars
    pub min_yes_ask_dollars: Option<f64>,
    /// Only include active markets (status = "ACTIVE")
    pub active_only: bool,
}

impl MarketsFilterParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn min_yes_ask_dollars(mut self, price: f64) -> Self {
        self.min_yes_ask_dollars = Some(price);
        self
    }

    pub fn active_only(mut self, active_only: bool) -> Self {
        self.active_only = active_only;
        self
    }
}

/// Filters markets based on the provided parameters.
///
/// This is a pure function that operates on pre-fetched market data.
/// The caller is responsible for fetching markets from the Kalshi API first.
///
/// # Example
///
/// ```ignore
/// // Fetch markets from API
/// let params = GetMarketsParams::new().series_ticker("KXNBAGAME");
/// let response = client.market().get_markets(params).await?;
///
/// // Filter them based on business criteria
/// let filter = MarketsFilterParams::new()
///     .min_yes_ask_dollars(0.50)
///     .active_only(true);
/// let filtered = filter_markets(response.markets, filter);
/// ```
pub fn filter_markets(markets: Vec<Market>, filter: MarketsFilterParams) -> Vec<FilteredMarket> {
    markets
        .into_iter()
        .filter_map(|m| {
            // Filter by active_only if set
            if filter.active_only && !matches!(m.status, MarketLifecycleStatus::Active) {
                return None;
            }

            // Filter by minimum yes ask price if set
            if let Some(min_price) = filter.min_yes_ask_dollars {
                let yes_ask_dollars: f64 = m.yes_ask_dollars.parse().ok()?;
                if yes_ask_dollars < min_price {
                    return None;
                }
            }

            Some(FilteredMarket {
                ticker: m.ticker,
                event_ticker: m.event_ticker,
                title: m.title,
                yes_bid_dollars: m.yes_bid_dollars,
                yes_ask_dollars: m.yes_ask_dollars,
                status: m.status,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_market(ticker: &str, yes_ask: &str, status: MarketLifecycleStatus) -> Market {
        Market {
            ticker: ticker.to_string(),
            event_ticker: "EVENT-1".to_string(),
            title: format!("Test Market {}", ticker),
            yes_bid_dollars: "0.45".to_string(),
            yes_ask_dollars: yes_ask.to_string(),
            status,
            // Fill in required fields with defaults
            market_type: crate::kalshi::resources::market::MarketType::Binary,
            yes_sub_title: String::new(),
            no_sub_title: String::new(),
            created_time: String::new(),
            open_time: String::new(),
            close_time: String::new(),
            latest_expiration_time: String::new(),
            settlement_timer_seconds: 0,
            no_bid_dollars: String::new(),
            no_ask_dollars: String::new(),
            last_price_dollars: String::new(),
            volume: 0,
            volume_fp: String::new(),
            volume_24h: 0,
            volume_24h_fp: String::new(),
            result: Default::default(),
            can_close_early: false,
            open_interest: 0,
            open_interest_fp: String::new(),
            notional_value_dollars: String::new(),
            previous_yes_bid_dollars: String::new(),
            previous_yes_ask_dollars: String::new(),
            previous_price_dollars: String::new(),
            liquidity_dollars: String::new(),
            expiration_value: String::new(),
            rules_primary: String::new(),
            rules_secondary: String::new(),
            price_level_structure: String::new(),
            price_ranges: vec![],
            expected_expiration_time: None,
            settlement_value: None,
            settlement_value_dollars: None,
            settlement_ts: None,
            fee_waiver_expiration_time: None,
            early_close_condition: None,
            strike_type: None,
            floor_strike: None,
            cap_strike: None,
            functional_strike: None,
            custom_strike: None,
            mve_collection_ticker: None,
            mve_selected_legs: None,
            primary_participant_key: None,
            is_provisional: false,
            subtitle: String::new(),
            expiration_time: String::new(),
            response_price_units: String::new(),
            yes_bid: 0.0,
            yes_ask: 0.0,
            no_bid: 0.0,
            no_ask: 0.0,
            last_price: 0.0,
            notional_value: 0,
            previous_yes_bid: 0,
            previous_yes_ask: 0,
            previous_price: 0,
            liquidity: 0,
            tick_size: 0,
        }
    }

    #[test]
    fn test_filter_markets_no_filters() {
        let markets = vec![
            make_test_market("MKT-1", "0.50", MarketLifecycleStatus::Active),
            make_test_market("MKT-2", "0.75", MarketLifecycleStatus::Closed),
        ];

        let filtered = filter_markets(markets, MarketsFilterParams::new());

        assert_eq!(filtered.len(), 2);
    }

    #[test]
    fn test_filter_markets_active_only() {
        let markets = vec![
            make_test_market("MKT-1", "0.50", MarketLifecycleStatus::Active),
            make_test_market("MKT-2", "0.75", MarketLifecycleStatus::Closed),
            make_test_market("MKT-3", "0.90", MarketLifecycleStatus::Active),
        ];

        let filtered = filter_markets(markets, MarketsFilterParams::new().active_only(true));

        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().all(|m| matches!(m.status, MarketLifecycleStatus::Active)));
    }

    #[test]
    fn test_filter_markets_min_price() {
        let markets = vec![
            make_test_market("MKT-1", "0.50", MarketLifecycleStatus::Active),
            make_test_market("MKT-2", "0.75", MarketLifecycleStatus::Active),
            make_test_market("MKT-3", "0.90", MarketLifecycleStatus::Active),
        ];

        let filtered = filter_markets(
            markets,
            MarketsFilterParams::new().min_yes_ask_dollars(0.70),
        );

        assert_eq!(filtered.len(), 2);
        for market in &filtered {
            let price: f64 = market.yes_ask_dollars.parse().unwrap();
            assert!(price >= 0.70);
        }
    }

    #[test]
    fn test_filter_markets_combined_filters() {
        let markets = vec![
            make_test_market("MKT-1", "0.50", MarketLifecycleStatus::Active),
            make_test_market("MKT-2", "0.95", MarketLifecycleStatus::Closed),
            make_test_market("MKT-3", "0.97", MarketLifecycleStatus::Active),
        ];

        let filtered = filter_markets(
            markets,
            MarketsFilterParams::new()
                .min_yes_ask_dollars(0.90)
                .active_only(true),
        );

        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].ticker, "MKT-3");
    }
}
