use std::ptr::NonNull;
use std::sync::mpsc::channel;

use block2::RcBlock;
use objc2::{AnyThread, rc::Retained};
use objc2_foundation::{NSDate, NSDateComponents, NSError};
use objc2_health_kit::{
    HKHealthStore, HKQuantityAggregationStyle, HKQuantityType, HKStatistics, HKStatisticsCollection,
    HKStatisticsCollectionQuery, HKStatisticsOptions, HKUnit,
};
use protocol::Statistics;

use crate::query::{Answer, failure, since};

// HealthKit merges the watch and the phone when it sums, so no step counts twice.
pub fn daily_statistics(
    store: &HKHealthStore,
    kind: &HKQuantityType,
    unit: Retained<HKUnit>,
    anchor: f64,
    from: Option<f64>,
) -> Answer<Vec<(f64, Statistics)>> {
    let (sender, answer) = channel();
    let interval = NSDateComponents::new();
    interval.setDay(1);
    let options = if unsafe { kind.aggregationStyle() } == HKQuantityAggregationStyle::Cumulative {
        HKStatisticsOptions::CumulativeSum
    } else {
        HKStatisticsOptions::DiscreteAverage
            | HKStatisticsOptions::DiscreteMin
            | HKStatisticsOptions::DiscreteMax
    };
    let query = unsafe {
        HKStatisticsCollectionQuery::initWithQuantityType_quantitySamplePredicate_options_anchorDate_intervalComponents(
            HKStatisticsCollectionQuery::alloc(),
            kind,
            since(from).as_deref(),
            options,
            &NSDate::dateWithTimeIntervalSince1970(anchor),
            &interval,
        )
    };
    let handler = RcBlock::new(
        move |_: NonNull<HKStatisticsCollectionQuery>,
              days: *mut HKStatisticsCollection,
              error: *mut NSError| {
            let days = unsafe { days.as_ref() }.ok_or_else(|| failure(error)).map(|days| unsafe {
                days.statistics()
                    .iter()
                    .filter_map(|day| {
                        Some((day.startDate().timeIntervalSince1970(), day_statistics(&day, &unit)?))
                    })
                    .collect()
            });
            let _ = sender.send(days);
        },
    );
    unsafe {
        query.setInitialResultsHandler(Some(&handler));
        store.executeQuery(&query);
    }
    answer
}

fn day_statistics(day: &HKStatistics, unit: &HKUnit) -> Option<Statistics> {
    unsafe {
        if let Some(sum) = day.sumQuantity() {
            return Some(Statistics::Cumulative { sum: sum.doubleValueForUnit(unit) });
        }
        Some(Statistics::Discrete {
            average: day.averageQuantity()?.doubleValueForUnit(unit),
            minimum: day.minimumQuantity()?.doubleValueForUnit(unit),
            maximum: day.maximumQuantity()?.doubleValueForUnit(unit),
        })
    }
}
