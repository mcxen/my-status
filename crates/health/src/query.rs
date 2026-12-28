use std::sync::mpsc::Receiver;
use std::time::Duration;

use objc2::rc::Retained;
use objc2_foundation::{NSDate, NSError, NSPredicate};
use objc2_health_kit::{HKQuery, HKQueryOptions};

use crate::SyncError;

// Years of heart rate take a while to summarise.
const PATIENCE: Duration = Duration::from_secs(300);

pub type Answer<T> = Receiver<Result<T, SyncError>>;

pub fn wait<T>(answer: Answer<T>) -> Result<T, SyncError> {
    answer.recv_timeout(PATIENCE).unwrap_or(Err(SyncError::NoAnswer))
}

pub fn since(from: Option<f64>) -> Option<Retained<NSPredicate>> {
    from.map(|from| unsafe {
        HKQuery::predicateForSamplesWithStartDate_endDate_options(
            Some(&NSDate::dateWithTimeIntervalSince1970(from)),
            None,
            HKQueryOptions::empty(),
        )
    })
}

pub fn failure(error: *mut NSError) -> SyncError {
    unsafe { error.as_ref() }.map_or(SyncError::NoAnswer, |error| SyncError::Health(error.code()))
}
