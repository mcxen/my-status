use objc2::rc::Retained;
use objc2_foundation::{NSCalendar, NSDate, NSDateFormatter, NSLocale, NSString, ns_string};
use protocol::CalendarDate;

const DAY: f64 = 24.0 * 3600.0;

// A watch may hand over samples days late, so every sync reads this far back again.
const OVERLAP: f64 = 7.0 * DAY;

// Sleep counts for the day it ends on. A night starts at 18:00, so naps stay with their own day.
pub const EVENING: f64 = 6.0 * 3600.0;

pub struct Dates {
    calendar: Retained<NSCalendar>,
    format: Retained<NSDateFormatter>,
}

impl Dates {
    pub fn new() -> Self {
        let format = NSDateFormatter::new();
        format.setLocale(Some(&NSLocale::localeWithLocaleIdentifier(ns_string!("en_US_POSIX"))));
        format.setDateFormat(Some(ns_string!("yyyy-MM-dd")));
        Self { calendar: NSCalendar::currentCalendar(), format }
    }

    pub fn date(&self, at: f64) -> CalendarDate {
        let date = self.format.stringFromDate(&NSDate::dateWithTimeIntervalSince1970(at));
        date.to_string().try_into().expect("the format above gives a date")
    }

    pub fn start_of(&self, date: &CalendarDate) -> f64 {
        let start = self.format.dateFromString(&NSString::from_str(date.as_str()));
        start.expect("the format above reads a date").timeIntervalSince1970()
    }

    pub fn start_of_day(&self, at: f64) -> f64 {
        self.calendar.startOfDayForDate(&NSDate::dateWithTimeIntervalSince1970(at)).timeIntervalSince1970()
    }

    pub fn overlap_start(&self, synced: f64) -> f64 {
        self.start_of_day(synced - OVERLAP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nights() {
        let dates = Dates::new();
        let midnight = dates.start_of_day(1_767_400_000.0);
        let day = dates.date(midnight);
        let night = |hours: f64| dates.date(midnight + hours * 3600.0 + EVENING);
        for end in [-5.0, 7.0, 15.0] {
            assert_eq!(night(end), day);
        }
        assert!(night(-7.0) < day);
        assert!(night(19.0) > day);
    }

    #[test]
    fn overlap() {
        let dates = Dates::new();
        let now = 1_767_400_000.0;
        let from = dates.overlap_start(now);
        assert_eq!(from, dates.start_of_day(from));
        assert_eq!(from, dates.start_of(&dates.date(from)));
        assert!((OVERLAP..OVERLAP + DAY).contains(&(now - from)));
    }
}
