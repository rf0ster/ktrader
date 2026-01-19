//! Request and response types for the Live Data resource.

use serde::{Deserialize, Serialize};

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
