//! Request and response types for the Incentive Programs resource.

use serde::{Deserialize, Serialize};

// =============================================================================
// ENUMS
// =============================================================================

/// Status filter for incentive programs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncentiveProgramStatus {
    All,
    Active,
    Upcoming,
    Closed,
    PaidOut,
}

/// Type filter for incentive programs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncentiveProgramType {
    All,
    Liquidity,
    Volume,
}

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// An incentive program.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncentiveProgram {
    /// Unique identifier for the incentive program
    pub id: String,

    /// The ticker symbol of the market associated with this incentive program
    pub market_ticker: String,

    /// Type of incentive program
    pub incentive_type: String,

    /// Start date of the incentive program
    pub start_date: String,

    /// End date of the incentive program
    pub end_date: String,

    /// Period reward amount in centi-cents
    pub period_reward: i64,

    /// Whether the program has been paid out
    pub paid_out: bool,

    /// Discount factor in basis points (optional)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount_factor_bps: Option<i32>,

    /// Target size for the incentive program (optional)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_size: Option<i32>,

    /// String representation of the target size for the incentive program (optional)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_size_fp: Option<String>,
}

/// Response from GET /incentive_programs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncentiveProgramsResponse {
    /// List of incentive programs
    pub incentive_programs: Vec<IncentiveProgram>,

    /// Cursor for pagination
    #[serde(default)]
    pub next_cursor: Option<String>,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /incentive_programs endpoint.
#[derive(Debug, Default, Clone)]
pub struct GetIncentiveProgramsParams {
    pub(crate) status: Option<String>,
    pub(crate) program_type: Option<String>,
    pub(crate) limit: Option<i32>,
    pub(crate) cursor: Option<String>,
}

impl GetIncentiveProgramsParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by status.
    pub fn status(mut self, status: IncentiveProgramStatus) -> Self {
        self.status = Some(match status {
            IncentiveProgramStatus::All => "all".to_string(),
            IncentiveProgramStatus::Active => "active".to_string(),
            IncentiveProgramStatus::Upcoming => "upcoming".to_string(),
            IncentiveProgramStatus::Closed => "closed".to_string(),
            IncentiveProgramStatus::PaidOut => "paid_out".to_string(),
        });
        self
    }

    /// Filter by type.
    pub fn program_type(mut self, program_type: IncentiveProgramType) -> Self {
        self.program_type = Some(match program_type {
            IncentiveProgramType::All => "all".to_string(),
            IncentiveProgramType::Liquidity => "liquidity".to_string(),
            IncentiveProgramType::Volume => "volume".to_string(),
        });
        self
    }

    /// Set page size limit.
    pub fn limit(mut self, limit: i32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set pagination cursor.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        if let Some(ref status) = self.status {
            pairs.push(("status", status.clone()));
        }
        if let Some(ref program_type) = self.program_type {
            pairs.push(("type", program_type.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit", limit.to_string()));
        }
        if let Some(ref cursor) = self.cursor {
            pairs.push(("cursor", cursor.clone()));
        }

        pairs
    }
}
