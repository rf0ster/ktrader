//! NBA Games filter - retrieves NBA game markets from Kalshi.

use serde::Serialize;

use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::Result;
use crate::kalshi::resources::market::{GetMarketsParams, MarketLifecycleStatus};

/// NBA game market data returned by the nba_games filter.
#[derive(Debug, Clone, Serialize)]
pub struct NbaGame {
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

/// Filter parameters for nba_games.
#[derive(Debug, Default)]
pub struct NbaGamesParams {
    /// Minimum yes ask price in dollars
    pub min_yes_ask_dollars: Option<f64>,
    /// Only include active markets (status = "ACTIVE")
    pub active_only: bool,
}

impl NbaGamesParams {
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

/// Retrieves NBA game markets from Kalshi with optional filtering.
///
/// Calls the GET /markets API with series_ticker="KXNBAGAME" and returns
/// a simplified view containing ticker, event_ticker, title, and prices.
///
/// # Example
///
/// ```ignore
/// // Get all NBA games
/// let games = nba_games(&client, NbaGamesParams::new()).await?;
///
/// // Get games with ask price >= $0.50
/// let params = NbaGamesParams::new().min_yes_ask_dollars(0.50);
/// let games = nba_games(&client, params).await?;
/// ```
pub async fn nba_games(client: &KalshiClient, filter: NbaGamesParams) -> Result<Vec<NbaGame>> {
    let params = GetMarketsParams::new().series_ticker("KXNBAGAME");

    let response = client.market().get_markets(params).await?;

    let games = response
        .markets
        .into_iter()
        .filter_map(|m| {
            // Filter by active_only if set
            if filter.active_only {
                if !matches!(m.status, MarketLifecycleStatus::Active) {
                    return None;
                }
            }

            // Filter by minimum yes ask price if set
            if let Some(min_price) = filter.min_yes_ask_dollars {
                let yes_ask_dollars: f64 = m.yes_ask_dollars.parse().ok()?;
                if yes_ask_dollars < min_price {
                    return None;
                }
            }

            Some(NbaGame {
                ticker: m.ticker,
                event_ticker: m.event_ticker,
                title: m.title,
                yes_bid_dollars: m.yes_bid_dollars,
                yes_ask_dollars: m.yes_ask_dollars,
                status: m.status,
            })
        })
        .collect();

    Ok(games)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_nba_games_filter() {
        let client = KalshiClient::new().expect("Failed to create client");
        let games = nba_games(&client, NbaGamesParams::new())
            .await
            .expect("Failed to get NBA games");

        println!("Found {} NBA games", games.len());
        for game in games.iter().take(3) {
            println!("  {} - {} - {}", game.ticker, game.event_ticker, game.title);
            assert!(!game.ticker.is_empty());
            assert!(!game.event_ticker.is_empty());
        }
    }

    #[tokio::test]
    async fn test_nba_games_with_min_price() {
        let client = KalshiClient::new().expect("Failed to create client");
        let params = NbaGamesParams::new().min_yes_ask_dollars(0.50);
        let games = nba_games(&client, params)
            .await
            .expect("Failed to get NBA games");

        for game in &games {
            let price: f64 = game.yes_ask_dollars.parse().unwrap();
            assert!(price >= 0.50, "Price {} should be >= 0.50", price);
        }
    }
}
