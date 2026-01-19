//! Incentive Programs resource for the Kalshi API.
//!
//! This module provides access to incentive program endpoints:
//! - GET /incentive_programs - List incentive programs with filtering

pub mod types;

pub use types::*;

use crate::kalshi::client::KalshiClient;
use crate::kalshi::error::{KalshiError, Result};

/// Handle for incentive program-related API operations.
///
/// Obtain this via `KalshiClient::incentive_programs()`.
pub struct IncentiveProgramsResource<'a> {
    client: &'a KalshiClient,
}

impl<'a> IncentiveProgramsResource<'a> {
    pub(crate) fn new(client: &'a KalshiClient) -> Self {
        Self { client }
    }

    /// Lists incentive programs with optional filtering.
    ///
    /// Incentives are rewards programs for trading activity on specific markets.
    ///
    /// This is a public endpoint - no authentication required.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters for filtering
    ///
    /// # Example
    ///
    /// ```ignore
    /// let params = GetIncentiveProgramsParams::new()
    ///     .status(IncentiveProgramStatus::Active)
    ///     .program_type(IncentiveProgramType::Liquidity)
    ///     .limit(50);
    /// let response = client.incentive_programs().get_incentive_programs(params).await?;
    /// for program in response.incentive_programs {
    ///     println!("{}: {}", program.market_ticker, program.incentive_type);
    /// }
    /// ```
    pub async fn get_incentive_programs(&self, params: GetIncentiveProgramsParams) -> Result<IncentiveProgramsResponse> {
        let query_pairs = params.to_query_pairs();

        let mut request = self.client.http_client
            .get(format!("{}/incentive_programs", self.client.base_url));

        for (key, value) in query_pairs {
            request = request.query(&[(key, value)]);
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(KalshiError::ApiError { status, message });
        }

        Ok(response.json().await?)
    }
}
