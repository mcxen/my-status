use device::Server;
use objc2_foundation::{NSDate, NSDateComponents, NSUserDefaults, ns_string};
use objc2_health_kit::HKHealthStore;
use protocol::{HALF_HOUR, HEART_RATE_TYPE, HeartRate, HeartRateSpan, Statistics};

use crate::SyncError;
use crate::days::Dates;
use crate::query::wait;
use crate::statistics::statistics;
use crate::types::quantity_types;

const SPAN: f64 = HALF_HOUR as f64 / 1000.0;

/// Sends the whole day so far, so what the phone could not read while it was locked follows later.
pub fn sync_heart_rate(server: &Server) -> Result<(), SyncError> {
    let now = NSDate::now().timeIntervalSince1970();
    let spans = read(Dates::new().start_of_day(now))?;
    if !spans.is_empty() {
        server.put_heart_rate(&HeartRate { spans }).map_err(SyncError::Send)?;
    }
    NSUserDefaults::standardUserDefaults().setDouble_forKey(now, ns_string!("heart_rate"));
    Ok(())
}

/// The watch hands over readings every few minutes. The first ones of each half hour are enough.
pub fn heart_rate_due() -> bool {
    let sent = NSUserDefaults::standardUserDefaults().doubleForKey(ns_string!("heart_rate"));
    new_span(sent, NSDate::now().timeIntervalSince1970())
}

fn new_span(sent: f64, now: f64) -> bool {
    (now / SPAN).floor() > (sent / SPAN).floor()
}

fn read(midnight: f64) -> Result<Vec<HeartRateSpan>, SyncError> {
    let store = unsafe { HKHealthStore::new() };
    let interval = NSDateComponents::new();
    interval.setSecond(SPAN as isize);
    let (_, kind, unit) =
        quantity_types().find(|(name, ..)| *name == HEART_RATE_TYPE).expect("the catalog has it");
    let spans = wait(statistics(&store, &kind, unit, &interval, midnight, Some(midnight)))?;
    Ok(spans
        .into_iter()
        .filter_map(|(start, statistics)| match statistics {
            Statistics::Discrete { average, minimum, maximum } if start >= midnight => {
                Some(HeartRateSpan { start: (start * 1000.0) as i64, average, minimum, maximum })
            }
            _ => None,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due() {
        let noon = 1_767_355_200.0;
        assert!(new_span(0.0, noon));
        assert!(new_span(noon - 1.0, noon));
        assert!(!new_span(noon, noon + 1799.0));
        assert!(new_span(noon + 1700.0, noon + 1800.0));
    }
}
