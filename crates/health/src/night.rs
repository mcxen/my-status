use protocol::{SleepSpan, SleepStage};

use crate::totals::CategorySample;

// Without a reading for this long, what follows is another sleep, such as a nap.
const PAUSE: f64 = 3600.0;

struct Span {
    stage: SleepStage,
    start: f64,
    end: f64,
}

/// The stages of the longest sleep in order. Only how long they took is kept, not when they were.
pub fn night(samples: &[CategorySample]) -> Vec<SleepSpan> {
    let mut sleeps: Vec<Vec<Span>> = Vec::new();
    for span in spans(samples) {
        match sleeps.last_mut() {
            Some(sleep) if sleep.last().is_some_and(|last| span.start - last.end < PAUSE) => sleep.push(span),
            _ => sleeps.push(vec![span]),
        }
    }
    let longest = sleeps.into_iter().max_by(|a, b| asleep(a).total_cmp(&asleep(b)));
    longest.map(in_order).unwrap_or_default()
}

// The watch and the phone may both record a night, so each moment gets one stage.
fn spans(samples: &[CategorySample]) -> Vec<Span> {
    let staged: Vec<_> =
        samples.iter().filter_map(|sample| Some((rank(sample.value)?, sample.start, sample.end))).collect();
    let mut times: Vec<f64> = staged.iter().flat_map(|&(_, start, end)| [start, end]).collect();
    times.sort_by(f64::total_cmp);
    times.dedup();
    times
        .windows(2)
        .filter_map(|time| {
            let (start, end) = (time[0], time[1]);
            let covering = staged.iter().filter(|&&(_, from, to)| from <= start && end <= to);
            let &((_, stage), ..) = covering.max_by_key(|((rank, _), ..)| *rank)?;
            Some(Span { stage, start, end })
        })
        .collect()
}

fn rank(value: i32) -> Option<(u8, SleepStage)> {
    match value {
        5 => Some((4, SleepStage::AsleepRem)),
        4 => Some((3, SleepStage::AsleepDeep)),
        3 => Some((2, SleepStage::AsleepCore)),
        1 => Some((1, SleepStage::AsleepUnspecified)),
        2 => Some((0, SleepStage::Awake)),
        _ => None,
    }
}

fn asleep(sleep: &[Span]) -> f64 {
    sleep.iter().filter(|span| span.stage != SleepStage::Awake).map(|span| span.end - span.start).sum()
}

fn in_order(sleep: Vec<Span>) -> Vec<SleepSpan> {
    let is_asleep = |span: &Span| span.stage != SleepStage::Awake;
    let (Some(first), Some(last)) = (sleep.iter().position(is_asleep), sleep.iter().rposition(is_asleep))
    else {
        return Vec::new();
    };
    let mut spans: Vec<SleepSpan> = Vec::new();
    let mut add = |stage, seconds: f64| match spans.last_mut() {
        _ if seconds <= 0.0 => {}
        Some(last) if last.stage == stage => last.minutes += seconds / 60.0,
        _ => spans.push(SleepSpan { stage, minutes: seconds / 60.0 }),
    };
    let mut at = sleep[first].start;
    for span in &sleep[first..=last] {
        add(SleepStage::Awake, span.start - at);
        add(span.stage, span.end - span.start);
        at = span.end;
    }
    spans
}

#[cfg(test)]
mod tests {
    use protocol::SleepStage::{AsleepCore, AsleepDeep, AsleepRem, Awake};

    use super::*;

    fn stages(samples: &[(i32, f64, f64)]) -> Vec<(SleepStage, f64)> {
        let samples: Vec<_> = samples
            .iter()
            .map(|&(value, start, end)| CategorySample { value, start: start * 60.0, end: end * 60.0 })
            .collect();
        night(&samples).iter().map(|span| (span.stage, span.minutes)).collect()
    }

    #[test]
    fn order() {
        assert_eq!(
            stages(&[(0, 0.0, 200.0), (4, 40.0, 70.0), (3, 10.0, 40.0), (3, 70.0, 80.0), (3, 80.0, 90.0)]),
            [(AsleepCore, 30.0), (AsleepDeep, 30.0), (AsleepCore, 20.0)]
        );
    }

    #[test]
    fn awake() {
        assert_eq!(
            stages(&[(2, 0.0, 5.0), (3, 5.0, 65.0), (2, 65.0, 70.0), (5, 80.0, 90.0), (2, 90.0, 99.0)]),
            [(AsleepCore, 60.0), (Awake, 15.0), (AsleepRem, 10.0)]
        );
    }

    #[test]
    fn two_sources() {
        assert_eq!(
            stages(&[(1, 0.0, 60.0), (4, 20.0, 40.0), (3, 0.0, 20.0), (3, 40.0, 60.0)]),
            [(AsleepCore, 20.0), (AsleepDeep, 20.0), (AsleepCore, 20.0)]
        );
    }

    #[test]
    fn nap() {
        assert_eq!(stages(&[(3, 0.0, 400.0), (3, 700.0, 730.0)]), [(AsleepCore, 400.0)]);
        assert_eq!(stages(&[(0, 0.0, 400.0), (2, 0.0, 9.0)]), []);
    }
}
