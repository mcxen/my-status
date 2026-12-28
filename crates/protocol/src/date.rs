use std::fmt::{self, Display};

use serde::{Deserialize, Serialize};

use crate::Refused;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[cfg_attr(test, schema(value_type = String, format = Date))]
#[serde(try_from = "String")]
pub struct CalendarDate(String);

impl CalendarDate {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The first day of its month.
    pub fn month(&self) -> Self {
        Self(format!("{}-01", &self.0[..7]))
    }

    // Days since 1 March of year 0, so that a leap day is the last of its year.
    fn number(&self) -> i64 {
        let part = |range: std::ops::Range<usize>| self.0[range].parse::<i64>().unwrap_or_default();
        let (month, day) = (part(5..7), part(8..10));
        let year = part(0..4) - i64::from(month < 3);
        let months = (month + 9) % 12;
        365 * year + year / 4 - year / 100 + year / 400 + (153 * months + 2) / 5 + day - 1
    }
}

/// Both days are part of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period {
    pub from: CalendarDate,
    pub to: CalendarDate,
}

impl Period {
    pub const DAYS: i64 = 366;

    pub fn check(&self) -> Result<(), Refused> {
        match self.to.number() - self.from.number() {
            0..Self::DAYS => Ok(()),
            _ => Err(Refused("a period is 1 to 366 days, from the first to the last")),
        }
    }
}

impl TryFrom<String> for CalendarDate {
    type Error = Refused;

    fn try_from(text: String) -> Result<Self, Refused> {
        if is_date(&text) { Ok(Self(text)) } else { Err(Refused("date")) }
    }
}

impl Display for CalendarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn is_date(text: &str) -> bool {
    let shaped = text.len() == 10
        && text.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if !shaped {
        return false;
    }
    let part = |range: std::ops::Range<usize>| text[range].parse::<u32>().unwrap_or_default();
    let (year, month, day) = (part(0..4), part(5..7), part(8..10));
    let leap = year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    (1..=days).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        let parsed = |text: &str| serde_json::from_value::<CalendarDate>(text.into()).is_ok();
        for text in ["2026-12-28", "2028-02-29", "2000-02-29"] {
            assert!(parsed(text), "{text}");
        }
        for text in
            ["2026-02-29", "2100-02-29", "2026-13-01", "2026-04-31", "2026-1-1", "20261228", "", "日期日1"]
        {
            assert!(!parsed(text), "{text}");
        }
    }

    #[test]
    fn periods() {
        let accepted = |from: &str, to: &str| {
            let date = |text: &str| serde_json::from_value(text.into()).unwrap();
            Period { from: date(from), to: date(to) }.check().is_ok()
        };
        assert!(accepted("2026-12-29", "2026-12-29"));
        assert!(accepted("2024-01-01", "2024-12-31"));
        assert!(!accepted("2025-01-01", "2026-01-02"));
        assert!(!accepted("2026-12-29", "2026-12-28"));
    }
}
