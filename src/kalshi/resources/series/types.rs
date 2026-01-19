//! Request and response types for the Series resource.

use serde::{Deserialize, Deserializer, Serialize};

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

/// Deserialize a Vec that may be null in the JSON, treating null as empty Vec.
fn deserialize_null_as_empty_vec<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let opt: Option<Vec<T>> = Option::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

// =============================================================================
// ENUMS
// =============================================================================

/// Fee type for a series.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeeType {
    Quadratic,
    QuadraticWithMakerFees,
    Flat,
}

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// Settlement source for a series.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementSource {
    /// Name of the settlement source
    #[serde(default)]
    pub name: String,

    /// URL to the settlement source
    #[serde(default)]
    pub url: String,
}

/// A series on Kalshi.
///
/// A series represents a template for recurring events that follow the same
/// format and rules (e.g., "Monthly Jobs Report", "Weekly Initial Jobless Claims").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Series {
    /// Ticker that identifies this series
    pub ticker: String,

    /// Description of the frequency (e.g., "weekly", "daily", "one-off")
    #[serde(default)]
    pub frequency: String,

    /// Title describing the series
    #[serde(default)]
    pub title: String,

    /// Category this series belongs to
    #[serde(default)]
    pub category: String,

    /// Tags specifying subjects this series relates to
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub tags: Vec<String>,

    /// Official sources used for market determination
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub settlement_sources: Vec<SettlementSource>,

    /// Direct link to the original filing of the contract
    #[serde(default)]
    pub contract_url: String,

    /// URL to the current terms of the contract
    #[serde(default)]
    pub contract_terms_url: String,

    /// Fee structure type
    pub fee_type: Option<FeeType>,

    /// Multiplier applied to fee calculations
    #[serde(default)]
    pub fee_multiplier: f64,

    /// List of additional trading prohibitions for this series
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub additional_prohibitions: Vec<String>,

    /// Internal product metadata of the series
    pub product_metadata: Option<serde_json::Value>,

    /// Total contracts traded across all events in this series
    pub volume: Option<i64>,

    /// String representation of volume
    pub volume_fp: Option<String>,
}

/// Response from GET /series
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesResponse {
    /// Array of series matching the query criteria
    pub series: Vec<Series>,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /series endpoint.
///
/// Use the builder pattern to construct query parameters.
///
/// # Example
///
/// ```ignore
/// let params = GetSeriesParams::new()
///     .category("economics")
///     .include_volume(true);
///
/// let series = client.series().get_series(params).await?;
/// ```
#[derive(Debug, Default, Clone)]
pub struct GetSeriesParams {
    pub(crate) category: Option<String>,
    pub(crate) tags: Option<String>,
    pub(crate) include_product_metadata: Option<bool>,
    pub(crate) include_volume: Option<bool>,
}

impl GetSeriesParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by category.
    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    /// Filter by tags.
    pub fn tags(mut self, tags: impl Into<String>) -> Self {
        self.tags = Some(tags.into());
        self
    }

    /// Include product metadata in response.
    pub fn include_product_metadata(mut self, include: bool) -> Self {
        self.include_product_metadata = Some(include);
        self
    }

    /// Include total volume traded across all events in each series.
    pub fn include_volume(mut self, include: bool) -> Self {
        self.include_volume = Some(include);
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        if let Some(ref category) = self.category {
            pairs.push(("category", category.clone()));
        }
        if let Some(ref tags) = self.tags {
            pairs.push(("tags", tags.clone()));
        }
        if let Some(include) = self.include_product_metadata {
            pairs.push(("include_product_metadata", include.to_string()));
        }
        if let Some(include) = self.include_volume {
            pairs.push(("include_volume", include.to_string()));
        }

        pairs
    }
}
