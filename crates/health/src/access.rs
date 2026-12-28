use std::sync::mpsc::channel;

use block2::RcBlock;
use objc2::{rc::Retained, runtime::Bool};
use objc2_foundation::{NSError, NSSet};
use objc2_health_kit::{HKHealthStore, HKObjectType};

use crate::SyncError;
use crate::query::failure;
use crate::types::{quantity_types, sample_types};

pub fn is_available() -> bool {
    unsafe { HKHealthStore::isHealthDataAvailable() }
}

pub fn request_access() -> Result<(), SyncError> {
    let quantities = quantity_types().map(|(_, kind, _)| Retained::into_super(kind));
    let samples = sample_types().map(|(_, kind)| kind);
    let types: Vec<Retained<HKObjectType>> = quantities.chain(samples).map(Retained::into_super).collect();
    let (sender, answer) = channel();
    let handler = RcBlock::new(move |asked: Bool, error: *mut NSError| {
        let _ = sender.send(if asked.as_bool() { Ok(()) } else { Err(failure(error)) });
    });
    unsafe {
        HKHealthStore::new().requestAuthorizationToShareTypes_readTypes_completion(
            None,
            Some(&NSSet::from_retained_slice(&types)),
            &handler,
        );
    }
    answer.recv().unwrap_or(Err(SyncError::NoAnswer))
}
