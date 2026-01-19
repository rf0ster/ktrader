//! Request and response types for the Live Data resource.

use serde::{Deserialize, Serialize};

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /live_data/batch endpoint.
#[derive(Debug, Default, Clone, Deserialize)]
pub struct GetLiveDatasParams {
    /// Milestone IDs to fetch (can be repeated in query string)
    #[serde(default)]
    pub milestone_ids: Vec<String>,
}

impl GetLiveDatasParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the milestone IDs to fetch.
    pub fn milestone_ids(mut self, ids: Vec<String>) -> Self {
        self.milestone_ids = ids;
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        self.milestone_ids
            .iter()
            .map(|id| ("milestone_ids", id.clone()))
            .collect()
    }
}

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// Live data for a milestone.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveData {
    /// Type of live data
    #[serde(rename = "type")]
    pub data_type: String,

    /// Live data details as a flexible object
    pub details: serde_json::Value,

    /// Milestone ID
    pub milestone_id: String,
}

/// Response from GET /live_data/{type}/milestone/{milestone_id}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveDataResponse {
    /// The live data
    pub live_data: LiveData,
}

/// Response from GET /live_data/batch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveDatasResponse {
    /// List of live data items
    pub live_datas: Vec<LiveData>,
}
