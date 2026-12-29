use serde::{Deserialize, Serialize};

use crate::Refused;

/// The heart rate of one day so far. It tells when the owner sleeps and trains, so only the owner reads it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields)]
pub struct HeartRate {
    pub spans: Vec<HeartRateSpan>,
}

/// Half an hour, in beats per minute. One without a reading is left out.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields)]
pub struct HeartRateSpan {
    /// Unix milliseconds.
    #[cfg_attr(test, ts(type = "number"))]
    pub start: i64,
    pub average: f64,
    pub minimum: f64,
    pub maximum: f64,
}

pub const HEART_RATE_TYPE: &str = "HKQuantityTypeIdentifierHeartRate";
pub const HALF_HOUR: i64 = 30 * 60 * 1000;

// The day on which summer time ends has 25 hours.
const DAY_SPANS: usize = 50;

impl HeartRate {
    pub fn check(&self) -> Result<(), Refused> {
        if self.spans.is_empty() || self.spans.len() > DAY_SPANS {
            return Err(Refused("number of spans"));
        }
        if !self.spans.is_sorted_by(|a, b| a.start + HALF_HOUR <= b.start) {
            return Err(Refused("spans out of order"));
        }
        if self.spans.iter().any(|span| span.minimum <= 0.0 || span.minimum > span.maximum) {
            return Err(Refused("heart rate"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans() {
        let day = |starts: &[i64], minimum: f64| {
            let span = |&start: &i64| HeartRateSpan {
                start: start * HALF_HOUR,
                average: 61.5,
                minimum,
                maximum: 80.0,
            };
            HeartRate { spans: starts.iter().map(span).collect() }.check()
        };
        assert_eq!(day(&[0, 1, 5], 52.0), Ok(()));
        assert!(day(&[], 52.0).is_err());
        assert!(day(&[1, 1], 52.0).is_err());
        assert!(day(&[2, 1], 52.0).is_err());
        assert!(day(&(0..51).collect::<Vec<_>>(), 52.0).is_err());
        assert!(day(&[0], 0.0).is_err());
        assert!(day(&[0], 81.0).is_err());
    }
}
