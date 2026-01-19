//! Request and response types for the Search resource.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// Response from GET /search/tags_by_categories
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagsByCategoriesResponse {
    /// Mapping of series categories to their associated tags
    pub tags_by_categories: HashMap<String, Vec<String>>,
}

/// A list of scopes for a competition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScopeList {
    /// List of scopes
    pub scopes: Vec<String>,
}

/// Filter details for a sport.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SportFilterDetails {
    /// List of scopes available for this sport
    pub scopes: Vec<String>,

    /// Mapping of competitions to their scope lists
    pub competitions: HashMap<String, ScopeList>,
}

/// Response from GET /search/filters_by_sport
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiltersBySportsResponse {
    /// Mapping of sports to their filter details
    pub filters_by_sports: HashMap<String, SportFilterDetails>,

    /// Ordered list of sports for display
    pub sport_ordering: Vec<String>,
}
