use std::ptr::NonNull;
use std::sync::mpsc::channel;

use block2::RcBlock;
use objc2::AnyThread;
use objc2_foundation::{NSArray, NSError};
use objc2_health_kit::{
    HKCategorySample, HKHealthStore, HKObjectQueryNoLimit, HKSample, HKSampleQuery, HKSampleType, HKWorkout,
};

use crate::query::{Answer, failure, since};
use crate::totals::CategorySample;

pub fn category_samples(
    store: &HKHealthStore,
    kind: &HKSampleType,
    from: Option<f64>,
) -> Answer<Vec<CategorySample>> {
    let (sender, answer) = channel();
    let handler = RcBlock::new(
        move |_: NonNull<HKSampleQuery>, samples: *mut NSArray<HKSample>, error: *mut NSError| {
            let samples = unsafe { samples.as_ref() }
                .ok_or_else(|| failure(error))
                .map(|samples| samples.iter().filter_map(|sample| category_sample(&sample)).collect());
            let _ = sender.send(samples);
        },
    );
    unsafe {
        let query = HKSampleQuery::initWithSampleType_predicate_limit_sortDescriptors_resultsHandler(
            HKSampleQuery::alloc(),
            kind,
            since(from).as_deref(),
            HKObjectQueryNoLimit,
            None,
            &handler,
        );
        store.executeQuery(&query);
    }
    answer
}

fn category_sample(sample: &HKSample) -> Option<CategorySample> {
    let value = unsafe {
        if let Some(workout) = sample.downcast_ref::<HKWorkout>() {
            workout.workoutActivityType().0 as i32
        } else {
            sample.downcast_ref::<HKCategorySample>()?.value() as i32
        }
    };
    let (start, end) = unsafe { (sample.startDate(), sample.endDate()) };
    Some(CategorySample { value, start: start.timeIntervalSince1970(), end: end.timeIntervalSince1970() })
}
