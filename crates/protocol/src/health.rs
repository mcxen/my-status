use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{CalendarDate, Refused};

mod catalog;
mod heart_rate;

pub use catalog::*;
pub use heart_rate::*;

// None, never 0: HealthKit does not tell an app whether the owner refused or there is nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct HealthDay {
    pub date: CalendarDate,
    pub step_count: Option<u32>,
    pub asleep_minutes: Option<u32>,
    pub apple_exercise_minutes: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct HealthMonth {
    pub start: CalendarDate,
    pub average_step_count: Option<u32>,
    pub average_asleep_minutes: Option<u32>,
    pub average_apple_exercise_minutes: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase")]
pub struct HealthHistory {
    pub days: Vec<HealthDay>,
    pub months: Vec<HealthMonth>,
    pub nights: Vec<SleepNight>,
    pub heart_rate: Vec<HeartRateSpan>,
}

/// The longest sleep that ended on a day, from the first minute asleep to the last. It has no time of day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields)]
pub struct SleepNight {
    pub date: CalendarDate,
    pub spans: Vec<SleepSpan>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields)]
pub struct SleepSpan {
    pub stage: SleepStage,
    pub minutes: f64,
}

/// The names of `HKCategoryValueSleepAnalysis`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase")]
pub enum SleepStage {
    Awake,
    AsleepUnspecified,
    AsleepCore,
    AsleepDeep,
    #[serde(rename = "asleepREM")]
    AsleepRem,
}

/// Keys are the type identifiers of HealthKit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields)]
pub struct HealthRecord {
    pub date: CalendarDate,
    pub quantities: BTreeMap<String, Statistics>,
    pub categories: BTreeMap<String, Vec<CategoryTotal>>,
    /// Empty when nothing was slept.
    pub night: Vec<SleepSpan>,
}

/// What HealthKit computes for a cumulative and for a discrete quantity.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(untagged, deny_unknown_fields)]
pub enum Statistics {
    Cumulative { sum: f64 },
    Discrete { average: f64, minimum: f64, maximum: f64 },
}

/// For a workout the value is its `HKWorkoutActivityType`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields)]
pub struct CategoryTotal {
    pub value: i32,
    pub count: u32,
    pub minutes: f64,
}

/// A type of which something is stored, from its first day to its last.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct HealthType {
    pub identifier: String,
    pub unit: Option<String>,
    pub first: CalendarDate,
    pub last: CalendarDate,
    pub days: u32,
}

/// Sent to the server, they replace everything stored from the first day to the last.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields)]
pub struct HealthRecords {
    pub days: Vec<HealthRecord>,
}

pub const RECORD_DAYS: usize = 50;
const DAY_MINUTES: f64 = 24.0 * 60.0;

fn whole(value: Option<f64>) -> Option<u32> {
    value.map(|v| v.round() as u32)
}

impl HealthMonth {
    pub fn rounded(
        start: CalendarDate,
        step_count: Option<f64>,
        asleep: Option<f64>,
        exercise: Option<f64>,
    ) -> Self {
        Self {
            start,
            average_step_count: whole(step_count),
            average_asleep_minutes: whole(asleep),
            average_apple_exercise_minutes: whole(exercise),
        }
    }
}

impl HealthDay {
    pub fn rounded(
        date: CalendarDate,
        step_count: Option<f64>,
        asleep: Option<f64>,
        exercise: Option<f64>,
    ) -> Self {
        Self {
            date,
            step_count: whole(step_count),
            asleep_minutes: whole(asleep),
            apple_exercise_minutes: whole(exercise),
        }
    }
}

impl HealthRecord {
    fn check(&self) -> Result<(), Refused> {
        let quantity = |name: &String| QUANTITY_TYPES.iter().any(|kind| kind.identifier == name);
        let category =
            |name: &String| name == WORKOUT_TYPE || CATEGORY_TYPES.iter().any(|kind| kind.identifier == name);
        if !self.quantities.keys().all(quantity) || !self.categories.keys().all(category) {
            return Err(Refused("unknown type"));
        }
        let minutes: f64 = self.night.iter().map(|span| span.minutes).sum();
        if self.night.iter().any(|span| span.minutes <= 0.0) || minutes > DAY_MINUTES {
            return Err(Refused("night"));
        }
        Ok(())
    }
}

impl HealthRecords {
    pub fn check(&self) -> Result<(), Refused> {
        if self.days.is_empty() || self.days.len() > RECORD_DAYS {
            return Err(Refused("number of days"));
        }
        if !self.days.is_sorted_by(|a, b| a.date < b.date) {
            return Err(Refused("days out of order"));
        }
        self.days.iter().try_for_each(HealthRecord::check)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(date: &str) -> HealthRecord {
        HealthRecord {
            date: date.to_owned().try_into().unwrap(),
            quantities: BTreeMap::new(),
            categories: BTreeMap::new(),
            night: Vec::new(),
        }
    }

    #[test]
    fn rounding() {
        let day =
            HealthDay::rounded("2026-12-28".to_owned().try_into().unwrap(), Some(2_182.4), Some(420.5), None);
        assert_eq!(
            (day.step_count, day.asleep_minutes, day.apple_exercise_minutes),
            (Some(2_182), Some(421), None)
        );
    }

    #[test]
    fn upload_days() {
        let upload =
            |dates: &[&str]| HealthRecords { days: dates.iter().map(|date| record(date)).collect() }.check();
        assert_eq!(upload(&["2026-12-27", "2026-12-28"]), Ok(()));
        assert!(upload(&[]).is_err());
        assert!(upload(&["2026-12-28", "2026-12-28"]).is_err());
        assert!(upload(&["2026-12-28", "2026-12-27"]).is_err());
        assert!(upload(&["2026-12-28"; RECORD_DAYS + 1]).is_err());
    }

    #[test]
    fn types() {
        let total = CategoryTotal { value: 0, count: 1, minutes: 0.0 };
        let mut day = record("2026-12-28");
        day.quantities
            .insert("HKQuantityTypeIdentifierStepCount".into(), Statistics::Cumulative { sum: 1.0 });
        day.categories.insert(SLEEP_TYPE.into(), vec![total]);
        day.categories.insert(WORKOUT_TYPE.into(), vec![total]);
        assert_eq!(day.check(), Ok(()));
        day.categories.insert("HKQuantityTypeIdentifierStepCount".into(), vec![total]);
        assert!(day.check().is_err());
    }

    #[test]
    fn nights() {
        let night = |minutes: &[f64]| {
            let spans = minutes.iter().map(|&minutes| SleepSpan { stage: SleepStage::AsleepRem, minutes });
            HealthRecord { night: spans.collect(), ..record("2026-12-28") }.check()
        };
        assert_eq!(night(&[90.5, 330.0]), Ok(()));
        assert!(night(&[0.0]).is_err());
        assert!(night(&[-1.0, 90.0]).is_err());
        assert!(night(&[800.0, 800.0]).is_err());
        assert_eq!(serde_json::to_string(&SleepStage::AsleepRem).unwrap(), r#""asleepREM""#);
    }

    #[test]
    fn statistics() {
        let read = serde_json::from_str::<Statistics>;
        assert_eq!(read(r#"{"sum":1.5}"#).unwrap(), Statistics::Cumulative { sum: 1.5 });
        assert_eq!(
            read(r#"{"average":2,"minimum":1,"maximum":3}"#).unwrap(),
            Statistics::Discrete { average: 2.0, minimum: 1.0, maximum: 3.0 }
        );
        for refused in [r#"{"sum":null}"#, r#"{"average":2}"#, r#"{"sum":1,"source":"iPhone"}"#] {
            assert!(read(refused).is_err(), "{refused}");
        }
    }
}
