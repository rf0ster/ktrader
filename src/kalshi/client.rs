//! Base Kalshi API client.

use reqwest::Client;
use std::path::PathBuf;

use crate::kalshi::error::Result;
use crate::kalshi::resources::events::EventsResource;
use crate::kalshi::resources::exchange::ExchangeResource;
use crate::kalshi::resources::market::MarketResource;
use crate::kalshi::resources::portfolio::PortfolioResource;
use crate::kalshi::resources::series::SeriesResource;

/// Base URL for the Kalshi API (production)
const KALSHI_API_BASE_URL: &str = "https://api.elections.kalshi.com/trade-api/v2";

/// Base URL for the Kalshi API (demo/paper trading)
#[allow(dead_code)]
const KALSHI_DEMO_API_BASE_URL: &str = "https://demo-api.kalshi.co/trade-api/v2";

/// The main client for interacting with the Kalshi API.
///
/// This struct holds all the state needed to make API requests.
/// Use the resource methods (e.g., `portfolio()`, `exchange()`) to access
/// specific API endpoints.
///
/// # Example
///
/// ```ignore
/// let client = KalshiClient::new()?;
///
/// // Get portfolio balance
/// let balance = client.portfolio().get_balance().await?;
///
/// // Get exchange status
/// let status = client.exchange().get_status().await?;
/// ```
pub struct KalshiClient {
    pub(crate) http_client: Client,
    pub(crate) base_url: String,
    pub(crate) api_key: String,
    pub(crate) rsa_key_path: PathBuf,
}

impl KalshiClient {
    /// Creates a new Kalshi client configured for production.
    pub fn new() -> Result<Self> {
        let http_client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()?;

        let api_key = std::fs::read_to_string("kalshi_api_key.txt")?
            .trim()
            .to_string();

        let rsa_key_path = PathBuf::from("kalshi_private_rsa.key");

        Ok(Self {
            http_client,
            base_url: KALSHI_API_BASE_URL.to_string(),
            api_key,
            rsa_key_path,
        })
    }

    /// Creates a new Kalshi client configured for the demo environment.
    #[allow(dead_code)]
    pub fn new_demo() -> Result<Self> {
        let mut client = Self::new()?;
        client.base_url = KALSHI_DEMO_API_BASE_URL.to_string();
        Ok(client)
    }

    /// Returns a handle to the Portfolio resource.
    ///
    /// Use this to access portfolio-related endpoints like balance and positions.
    pub fn portfolio(&self) -> PortfolioResource<'_> {
        PortfolioResource::new(self)
    }

    /// Returns a handle to the Exchange resource.
    ///
    /// Use this to access exchange-related endpoints like status.
    pub fn exchange(&self) -> ExchangeResource<'_> {
        ExchangeResource::new(self)
    }

    /// Returns a handle to the Market resource.
    ///
    /// Use this to access market-related endpoints like listing and getting markets.
    pub fn market(&self) -> MarketResource<'_> {
        MarketResource::new(self)
    }

    /// Returns a handle to the Events resource.
    ///
    /// Use this to access event-related endpoints like listing events.
    pub fn events(&self) -> EventsResource<'_> {
        EventsResource::new(self)
    }

    /// Returns a handle to the Series resource.
    ///
    /// Use this to access series-related endpoints like listing series.
    pub fn series(&self) -> SeriesResource<'_> {
        SeriesResource::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = KalshiClient::new();
        assert!(client.is_ok());
    }

    #[test]
    fn test_demo_client() {
        let client = KalshiClient::new_demo().unwrap();
        assert!(client.base_url.contains("demo"));
    }
}
