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
pub fn statistics(
    store: &HKHealthStore,
    kind: &HKQuantityType,
    unit: Retained<HKUnit>,
    interval: &NSDateComponents,
    anchor: f64,
    from: Option<f64>,
) -> Answer<Vec<(f64, Statistics)>> {
    let (sender, answer) = channel();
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
            interval,
        )
    };
    let handler = RcBlock::new(
        move |_: NonNull<HKStatisticsCollectionQuery>,
              spans: *mut HKStatisticsCollection,
              error: *mut NSError| {
            let spans = unsafe { spans.as_ref() }.ok_or_else(|| failure(error)).map(|spans| unsafe {
                spans
                    .statistics()
                    .iter()
                    .filter_map(|span| {
                        Some((span.startDate().timeIntervalSince1970(), span_statistics(&span, &unit)?))
                    })
                    .collect()
            });
            let _ = sender.send(spans);
        },
    );
    unsafe {
        query.setInitialResultsHandler(Some(&handler));
        store.executeQuery(&query);
    }
    answer
}

fn span_statistics(span: &HKStatistics, unit: &HKUnit) -> Option<Statistics> {
    unsafe {
        if let Some(sum) = span.sumQuantity() {
            return Some(Statistics::Cumulative { sum: sum.doubleValueForUnit(unit) });
        }
        Some(Statistics::Discrete {
            average: span.averageQuantity()?.doubleValueForUnit(unit),
            minimum: span.minimumQuantity()?.doubleValueForUnit(unit),
            maximum: span.maximumQuantity()?.doubleValueForUnit(unit),
        })
    }
}
