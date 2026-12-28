use std::ptr::NonNull;
use std::sync::Arc;
use std::thread;

use block2::RcBlock;
use objc2::runtime::Bool;
use objc2::{AnyThread, rc::Retained};
use objc2_foundation::{NSArray, NSError, NSSet};
use objc2_health_kit::{
    HKCategoryTypeIdentifierSleepAnalysis, HKHealthStore, HKObjectType, HKObserverQuery,
    HKObserverQueryCompletionHandler, HKQuantityTypeIdentifierStepCount, HKQueryDescriptor, HKSampleType,
    HKUpdateFrequency,
};

// Every sync sends all types, so the ones that change through the day and the night are enough.
fn watched() -> impl Iterator<Item = Retained<HKSampleType>> {
    let steps = unsafe { HKObjectType::quantityTypeForIdentifier(HKQuantityTypeIdentifierStepCount) };
    let sleep = unsafe { HKObjectType::categoryTypeForIdentifier(HKCategoryTypeIdentifierSleepAnalysis) };
    let workouts = unsafe { HKObjectType::workoutType() };
    [steps.map(Retained::into_super), sleep.map(Retained::into_super), Some(Retained::into_super(workouts))]
        .into_iter()
        .flatten()
}

// Call at every launch: iOS starts the app in the background for new samples, and stops
// doing so when an update is not answered through its completion handler.
pub fn watch(changed: impl Fn() + Send + Sync + 'static) {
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
    let descriptors: Vec<_> = watched()
        .map(|kind| unsafe {
            store.enableBackgroundDeliveryForType_frequency_withCompletion(
                &kind,
                HKUpdateFrequency::Hourly,
                &RcBlock::new(|_: Bool, _: *mut NSError| {}),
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
