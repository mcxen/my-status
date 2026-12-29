use std::collections::BTreeMap;

use objc2_foundation::{NSDate, NSDateComponents};
use objc2_health_kit::HKHealthStore;
use protocol::{CalendarDate, HealthRecord, SLEEP_TYPE};

use crate::SyncError;
use crate::days::{Dates, EVENING};
use crate::night::night;
use crate::query::wait;
use crate::samples::category_samples;
use crate::statistics::statistics;
use crate::totals::{CategorySample, category_totals};
use crate::types::{quantity_types, sample_types};

pub fn read(dates: &Dates, from: Option<f64>) -> Result<Vec<HealthRecord>, SyncError> {
    let store = unsafe { HKHealthStore::new() };
    let anchor = dates.start_of_day(NSDate::now().timeIntervalSince1970());
    let day = NSDateComponents::new();
    day.setDay(1);
    let quantities: Vec<_> = quantity_types()
        .map(|(name, kind, unit)| (name, statistics(&store, &kind, unit, &day, anchor, from)))
        .collect();
    let samples: Vec<_> = sample_types()
        .map(|(name, kind)| {
            let shift = if name == SLEEP_TYPE { EVENING } else { 0.0 };
            (name, shift, category_samples(&store, &kind, from.map(|from| from - shift)))
        })
        .collect();

    let mut records = BTreeMap::new();
    for (name, answer) in quantities {
        for (start, statistics) in wait(answer)? {
            record(&mut records, dates.date(start)).quantities.insert(name.to_owned(), statistics);
        }
    }
    for (name, shift, answer) in samples {
        let mut days: BTreeMap<CalendarDate, Vec<CategorySample>> = BTreeMap::new();
        for sample in wait(answer)? {
            let at = if name == SLEEP_TYPE { sample.end } else { sample.start };
            days.entry(dates.date(at + shift)).or_default().push(sample);
        }
        for (date, samples) in days {
            let record = record(&mut records, date);
            if name == SLEEP_TYPE {
                record.night = night(&samples);
            }
            record.categories.insert(name.to_owned(), category_totals(name, samples));
        }
    }
    // The queries also return what only reaches into the first day, which is not a whole day.
    let first = from.map(|from| dates.date(from));
    Ok(records.into_values().filter(|record| Some(&record.date) >= first.as_ref()).collect())
}

fn record(records: &mut BTreeMap<CalendarDate, HealthRecord>, date: CalendarDate) -> &mut HealthRecord {
    records.entry(date.clone()).or_insert(HealthRecord {
        date,
        quantities: BTreeMap::new(),
        categories: BTreeMap::new(),
        night: Vec::new(),
    })
}
