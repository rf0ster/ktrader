//! Request and response types for the Exchange resource.

use serde::{Deserialize, Serialize};

use crate::kalshi::resources::series::FeeType;

// =============================================================================
// ENUMS
// =============================================================================

/// Announcement type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnnouncementType {
    Info,
    Warning,
    Error,
}

/// Announcement status.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnnouncementStatus {
    Active,
    Inactive,
}

// =============================================================================
// RESPONSE TYPES
// =============================================================================

/// Response from GET /exchange/status
///
/// This endpoint is public (no authentication required).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExchangeStatus {
    /// Whether the exchange is currently open for trading
    pub trading_active: bool,

    /// Whether the exchange is in maintenance mode
    pub exchange_active: bool,

    /// Estimated time when the exchange will resume (ISO 8601 format)
    pub exchange_estimated_resume_time: Option<String>,
}

/// An exchange-wide announcement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Announcement {
    /// The type of the announcement
    #[serde(rename = "type")]
    pub announcement_type: AnnouncementType,

    /// The message contained within the announcement
    pub message: String,

    /// The time the announcement was delivered
    pub delivery_time: String,

    /// The current status of this announcement
    pub status: AnnouncementStatus,
}

/// Response from GET /exchange/announcements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnnouncementsResponse {
    /// A list of exchange-wide announcements
    pub announcements: Vec<Announcement>,
}

/// Daily schedule for trading hours.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailySchedule {
    /// Opening time in ET format HH:MM
    pub open_time: String,

    /// Closing time in ET format HH:MM
    pub close_time: String,
}

/// Weekly schedule for trading hours.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeeklySchedule {
    /// Start date and time for when this weekly schedule is effective
    pub start_time: String,

    /// End date and time for when this weekly schedule is no longer effective
    pub end_time: String,

    /// Trading hours for Monday
    #[serde(default)]
    pub monday: Vec<DailySchedule>,

    /// Trading hours for Tuesday
    #[serde(default)]
    pub tuesday: Vec<DailySchedule>,

    /// Trading hours for Wednesday
    #[serde(default)]
    pub wednesday: Vec<DailySchedule>,

    /// Trading hours for Thursday
    #[serde(default)]
    pub thursday: Vec<DailySchedule>,

    /// Trading hours for Friday
    #[serde(default)]
    pub friday: Vec<DailySchedule>,

    /// Trading hours for Saturday
    #[serde(default)]
    pub saturday: Vec<DailySchedule>,

    /// Trading hours for Sunday
    #[serde(default)]
    pub sunday: Vec<DailySchedule>,
}

/// Scheduled maintenance window.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaintenanceWindow {
    /// Start date and time of the maintenance window
    pub start_datetime: String,

    /// End date and time of the maintenance window
    pub end_datetime: String,
}

/// Exchange schedule.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    /// The standard operating hours of the exchange
    #[serde(default)]
    pub standard_hours: Vec<WeeklySchedule>,

    /// Scheduled maintenance windows
    #[serde(default)]
    pub maintenance_windows: Vec<MaintenanceWindow>,
}

/// Response from GET /exchange/schedule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleResponse {
    /// The exchange schedule
    pub schedule: Schedule,
}

/// Response from GET /exchange/user_data_timestamp
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDataTimestampResponse {
    /// Timestamp when user data was last updated
    pub as_of_time: String,
}

/// Fee change for a series.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesFeeChange {
    /// Unique identifier for this fee change
    pub id: String,

    /// Series ticker this fee change applies to
    pub series_ticker: String,

    /// New fee type for the series
    pub fee_type: FeeType,

    /// New fee multiplier for the series
    pub fee_multiplier: f64,

    /// Timestamp when this fee change is scheduled to take effect
    pub scheduled_ts: String,
}

/// Response from GET /series/fee_changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeeChangesResponse {
    /// List of fee changes
    pub series_fee_change_arr: Vec<SeriesFeeChange>,
}

// =============================================================================
// REQUEST TYPES
// =============================================================================

/// Parameters for GET /series/fee_changes endpoint.
#[derive(Debug, Default, Clone)]
pub struct GetFeeChangesParams {
    pub(crate) series_ticker: Option<String>,
    pub(crate) show_historical: Option<bool>,
}

impl GetFeeChangesParams {
    /// Create a new empty params builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by series ticker.
    pub fn series_ticker(mut self, ticker: impl Into<String>) -> Self {
        self.series_ticker = Some(ticker.into());
        self
    }

    /// Include historical fee changes.
    pub fn show_historical(mut self, show: bool) -> Self {
        self.show_historical = Some(show);
        self
    }

    /// Build query parameters as key-value pairs.
    pub(crate) fn to_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        if let Some(ref ticker) = self.series_ticker {
            pairs.push(("series_ticker", ticker.clone()));
        }
        if let Some(show) = self.show_historical {
            pairs.push(("show_historical", show.to_string()));
        }

        pairs
    }
}
