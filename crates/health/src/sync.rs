use device::{SendError, Server};
use objc2_foundation::{NSDate, NSUserDefaults, ns_string};
use protocol::{HealthRecords, RECORD_DAYS};

use crate::days::Dates;
use crate::read::read;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncError {
    Health(isize),
    NoAnswer,
    // Also what a refused permission looks like: HealthKit does not tell them apart.
    NoData,
    Send(SendError),
}

pub fn sync(server: &Server) -> Result<(), SyncError> {
    let defaults = NSUserDefaults::standardUserDefaults();
    let dates = Dates::new();
    let now = NSDate::now().timeIntervalSince1970();
    let from = synced_at().map(|synced| dates.overlap_start(synced));
    let days = read(&dates, from)?;
    if days.is_empty() {
        return Err(SyncError::NoData);
    }
    // The first upload is long, so an interrupted one goes on from the last days that arrived.
    for days in days.chunks(RECORD_DAYS) {
        server.put_health_records(&HealthRecords { days: days.to_vec() }).map_err(SyncError::Send)?;
        if let Some(last) = days.last() {
            defaults.setDouble_forKey(dates.start_of(&last.date), ns_string!("synced"));
        }
    }
    defaults.setDouble_forKey(now, ns_string!("synced"));
    Ok(())
}

pub fn synced_at() -> Option<f64> {
    let synced = NSUserDefaults::standardUserDefaults().doubleForKey(ns_string!("synced"));
    (synced > 0.0).then_some(synced)
}

pub fn start_over() {
    NSUserDefaults::standardUserDefaults().removeObjectForKey(ns_string!("synced"));
}
