use serde::{Deserialize, Serialize};

use crate::CalendarDate;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct Rates {
    pub days: Vec<PoundRate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct PoundRate {
    pub date: CalendarDate,
    pub cny: f64,
    pub usd: f64,
    pub eur: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase")]
pub struct Quotas {
    pub opencode_go: Option<Vec<Quota>>,
    pub command_code: Option<Vec<Quota>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase")]
pub struct Quota {
    pub period: QuotaPeriod,
    pub percent_left: u32,
    /// Unix milliseconds.
    /// `None` for a window that starts with the next use.
    pub resets_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase")]
pub enum QuotaPeriod {
    FiveHours,
    Week,
    Month,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct Balance {
    pub currency: String,
    pub amount: f64,
}
