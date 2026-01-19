//! Request and response types for the Milestones resource.

use serde::{Deserialize, Serialize};

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// A milestone on Kalshi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    /// Unique identifier for the milestone
    pub id: String,

    /// Category of the milestone
    pub category: String,

    /// Type of the milestone
    #[serde(rename = "type")]
    pub milestone_type: String,

    /// Start date of the milestone
    pub start_date: String,

    /// End date of the milestone, if any
    #[serde(default)]
    pub end_date: Option<String>,

    /// List of event tickers related to this milestone
    pub related_event_tickers: Vec<String>,

    /// Title of the milestone
    pub title: String,

    /// Notification message for the milestone
    pub notification_message: String,

    /// Source id of milestone if available
    #[serde(default)]
    pub source_id: Option<String>,

    /// Additional details about the milestone
    pub details: serde_json::Value,

    /// Primary event tickers
    pub primary_event_tickers: Vec<String>,

    /// Last updated timestamp
    pub last_updated_ts: String,
}

/// Response from GET /milestones/{milestone_id}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MilestoneResponse {
    /// The milestone data
    pub milestone: Milestone,
}

/// Response from GET /milestones
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MilestonesResponse {
    /// List of milestones
    pub milestones: Vec<Milestone>,

    /// Cursor for pagination
    #[serde(default)]
    pub cursor: Option<String>,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /milestones endpoint.
#[derive(Debug, Default, Clone)]
pub struct GetMilestonesParams {
    pub(crate) limit: i32,
    pub(crate) minimum_start_date: Option<String>,
    pub(crate) category: Option<String>,
    pub(crate) competition: Option<String>,
    pub(crate) source_id: Option<String>,
    pub(crate) milestone_type: Option<String>,
    pub(crate) related_event_ticker: Option<String>,
    pub(crate) cursor: Option<String>,
}

impl GetMilestonesParams {
    /// Create a new params builder with required limit.
    pub fn new(limit: i32) -> Self {
        Self {
            limit,
            ..Default::default()
        }
    }

    /// Filter by minimum start date (RFC3339 format).
    pub fn minimum_start_date(mut self, date: impl Into<String>) -> Self {
        self.minimum_start_date = Some(date.into());
        self
    }

    /// Filter by category.
    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    /// Filter by competition.
    pub fn competition(mut self, competition: impl Into<String>) -> Self {
        self.competition = Some(competition.into());
        self
    }

    /// Filter by source ID.
    pub fn source_id(mut self, source_id: impl Into<String>) -> Self {
        self.source_id = Some(source_id.into());
        self
    }

    /// Filter by milestone type.
    pub fn milestone_type(mut self, milestone_type: impl Into<String>) -> Self {
        self.milestone_type = Some(milestone_type.into());
        self
    }

    /// Filter by related event ticker.
    pub fn related_event_ticker(mut self, ticker: impl Into<String>) -> Self {
        self.related_event_ticker = Some(ticker.into());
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

        pairs.push(("limit", self.limit.to_string()));

        if let Some(ref date) = self.minimum_start_date {
            pairs.push(("minimum_start_date", date.clone()));
        }
        if let Some(ref category) = self.category {
            pairs.push(("category", category.clone()));
        }
        if let Some(ref competition) = self.competition {
            pairs.push(("competition", competition.clone()));
        }
        if let Some(ref source_id) = self.source_id {
            pairs.push(("source_id", source_id.clone()));
        }
        if let Some(ref milestone_type) = self.milestone_type {
            pairs.push(("type", milestone_type.clone()));
        }
        if let Some(ref ticker) = self.related_event_ticker {
            pairs.push(("related_event_ticker", ticker.clone()));
        }
        if let Some(ref cursor) = self.cursor {
            pairs.push(("cursor", cursor.clone()));
        }

        pairs
    }
}
