use std::ptr::NonNull;
use std::sync::Arc;
use std::thread;

use block2::RcBlock;
use objc2::runtime::Bool;
use objc2::{AnyThread, rc::Retained};
use objc2_foundation::{NSArray, NSError, NSSet};
use objc2_health_kit::{
    HKCategoryTypeIdentifierSleepAnalysis, HKHealthStore, HKObjectType, HKObserverQuery,
    HKObserverQueryCompletionHandler, HKQuantityTypeIdentifierHeartRate, HKQuantityTypeIdentifierStepCount,
    HKQueryDescriptor, HKSampleType, HKUpdateFrequency,
};

// Every sync sends all types, so the ones that change through the day and the night are enough.
pub fn watch(changed: impl Fn() + Send + Sync + 'static) {
    let steps = unsafe { HKObjectType::quantityTypeForIdentifier(HKQuantityTypeIdentifierStepCount) };
    let sleep = unsafe { HKObjectType::categoryTypeForIdentifier(HKCategoryTypeIdentifierSleepAnalysis) };
    let workouts = unsafe { HKObjectType::workoutType() };
    let kinds = [
        steps.map(Retained::into_super),
        sleep.map(Retained::into_super),
        Some(Retained::into_super(workouts)),
    ];
    observe(kinds.into_iter().flatten(), HKUpdateFrequency::Hourly, changed);
}

pub fn watch_heart_rate(changed: impl Fn() + Send + Sync + 'static) {
    let kind = unsafe { HKObjectType::quantityTypeForIdentifier(HKQuantityTypeIdentifierHeartRate) };
    observe(kind.map(Retained::into_super).into_iter(), HKUpdateFrequency::Immediate, changed);
}

// Call at every launch: iOS starts the app in the background for new samples, and stops
// doing so when an update is not answered through its completion handler.
fn observe(
    kinds: impl Iterator<Item = Retained<HKSampleType>>,
    frequency: HKUpdateFrequency,
    changed: impl Fn() + Send + Sync + 'static,
) {
    let changed = Arc::new(changed);
    let handler = RcBlock::new(
        move |_: NonNull<HKObserverQuery>,
              _: *mut NSSet<HKSampleType>,
              done: HKObserverQueryCompletionHandler,
              error: *mut NSError| {
            let done = Completion(unsafe { RcBlock::copy(done) });
            let changed = Arc::clone(&changed);
            let failed = !error.is_null();
            thread::spawn(move || {
                if !failed {
                    changed();
                }
                done.call();
            });
        },
    );
    let store = unsafe { HKHealthStore::new() };
    let descriptors: Vec<_> = kinds
        .map(|kind| unsafe {
            store.enableBackgroundDeliveryForType_frequency_withCompletion(
                &kind,
                frequency,
                &RcBlock::new(|_: Bool, error: *mut NSError| {
                    if let Some(error) = error.as_ref() {
                        eprintln!("background delivery: {error}");
                    }
                }),
            );
            HKQueryDescriptor::initWithSampleType_predicate(HKQueryDescriptor::alloc(), &kind, None)
        })
        .collect();
    unsafe {
        store.executeQuery(&HKObserverQuery::initWithQueryDescriptors_updateHandler(
            HKObserverQuery::alloc(),
            &NSArray::from_retained_slice(&descriptors),
            &handler,
        ));
    }
}

struct Completion(Option<RcBlock<dyn Fn()>>);

// HealthKit documents that the handler may be called from any thread.
unsafe impl Send for Completion {}

impl Completion {
    fn call(self) {
        if let Some(done) = self.0 {
            done.call(());
        }
    }
}
