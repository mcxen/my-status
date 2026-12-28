use std::collections::BTreeMap;

use protocol::{CategoryTotal, SLEEP_TYPE};

#[derive(Clone, Copy)]
pub struct CategorySample {
    pub value: i32,
    pub start: f64,
    pub end: f64,
}

// AsleepREM, AsleepDeep, AsleepCore, AsleepUnspecified: a named stage wins over a plain "asleep".
const ASLEEP: [i32; 4] = [5, 4, 3, 1];

pub fn category_totals(kind: &str, samples: Vec<CategorySample>) -> Vec<CategoryTotal> {
    let mut values: BTreeMap<i32, Vec<CategorySample>> = BTreeMap::new();
    for sample in samples {
        values.entry(sample.value).or_default().push(sample);
    }
    let mut totals = Vec::new();
    if kind == SLEEP_TYPE {
        let mut asleep = Vec::new();
        for value in ASLEEP {
            let Some(samples) = values.remove(&value) else { continue };
            let (before, count) = (covered_minutes(&asleep), samples.len() as u32);
            asleep.extend(samples);
            totals.push(CategoryTotal { value, count, minutes: covered_minutes(&asleep) - before });
        }
    }
    totals.extend(values.into_iter().map(|(value, samples)| CategoryTotal {
        value,
        count: samples.len() as u32,
        minutes: covered_minutes(&samples),
    }));
    totals
}

// The watch and the phone may both record a night, so overlapping samples count once.
fn covered_minutes(samples: &[CategorySample]) -> f64 {
    let mut samples = samples.to_vec();
    samples.sort_by(|a, b| a.start.total_cmp(&b.start));
    let mut counted_to = f64::NEG_INFINITY;
    let mut seconds = 0.0;
    for sample in samples {
        seconds += (sample.end - sample.start.max(counted_to)).max(0.0);
        counted_to = counted_to.max(sample.end);
    }
    seconds / 60.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn totals(kind: &str, samples: &[(i32, f64, f64)]) -> Vec<(i32, u32, f64)> {
        let samples = samples
            .iter()
            .map(|&(value, start, end)| CategorySample { value, start: start * 3600.0, end: end * 3600.0 })
            .collect();
        category_totals(kind, samples).iter().map(|total| (total.value, total.count, total.minutes)).collect()
    }

    #[test]
    fn stages() {
        assert_eq!(
            totals(SLEEP_TYPE, &[(0, 0.0, 9.0), (3, 1.0, 3.0), (2, 3.0, 4.0), (5, 4.0, 5.0)]),
            [(5, 1, 60.0), (3, 1, 120.0), (0, 1, 540.0), (2, 1, 60.0)]
        );
    }

    #[test]
    fn overlapping_sources() {
        assert_eq!(
            totals(SLEEP_TYPE, &[(4, 2.0, 3.0), (1, 0.0, 4.0), (3, 3.5, 5.0)]),
            [(4, 1, 60.0), (3, 1, 90.0), (1, 1, 150.0)]
        );
    }

    #[test]
    fn events() {
        let kind = "HKCategoryTypeIdentifierHeadache";
        assert_eq!(
            totals(kind, &[(3, 1.0, 1.0), (3, 2.0, 2.5), (4, 2.0, 3.0)]),
            [(3, 2, 30.0), (4, 1, 60.0)]
        );
        assert_eq!(totals(kind, &[]), []);
    }
}
