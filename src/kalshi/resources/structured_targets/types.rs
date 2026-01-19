//! Request and response types for the Structured Targets resource.

use serde::{Deserialize, Serialize};

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// A structured target.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredTarget {
    /// Unique identifier for the structured target
    #[serde(default)]
    pub id: Option<String>,

    /// Name of the structured target
    #[serde(default)]
    pub name: Option<String>,

    /// Type of the structured target
    #[serde(rename = "type", default)]
    pub target_type: Option<String>,

    /// Additional details about the structured target
    #[serde(default)]
    pub details: Option<serde_json::Value>,

    /// External source identifier
    #[serde(default)]
    pub source_id: Option<String>,

    /// Timestamp when this structured target was last updated
    #[serde(default)]
    pub last_updated_ts: Option<String>,
}

/// Response from GET /structured_targets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredTargetsResponse {
    /// List of structured targets
    #[serde(default)]
    pub structured_targets: Vec<StructuredTarget>,

    /// Pagination cursor for the next page
    #[serde(default)]
    pub cursor: Option<String>,
}

/// Response from GET /structured_targets/{structured_target_id}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredTargetResponse {
    /// The structured target
    #[serde(default)]
    pub structured_target: Option<StructuredTarget>,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /structured_targets endpoint.
#[derive(Debug, Default, Clone)]
pub struct GetStructuredTargetsParams {
    pub(crate) target_type: Option<String>,
    pub(crate) competition: Option<String>,
    pub(crate) page_size: Option<i32>,
    pub(crate) cursor: Option<String>,
}

impl GetStructuredTargetsParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by structured target type.
    pub fn target_type(mut self, target_type: impl Into<String>) -> Self {
        self.target_type = Some(target_type.into());
        self
    }

    /// Filter by competition.
    pub fn competition(mut self, competition: impl Into<String>) -> Self {
        self.competition = Some(competition.into());
        self
    }

    /// Set page size (1-2000, default 100).
    pub fn page_size(mut self, size: i32) -> Self {
        self.page_size = Some(size);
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

        if let Some(ref target_type) = self.target_type {
            pairs.push(("type", target_type.clone()));
        }
        if let Some(ref competition) = self.competition {
            pairs.push(("competition", competition.clone()));
        }
        if let Some(size) = self.page_size {
            pairs.push(("page_size", size.to_string()));
        }
        if let Some(ref cursor) = self.cursor {
            pairs.push(("cursor", cursor.clone()));
        }

        pairs
    }
}
