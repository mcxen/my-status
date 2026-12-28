use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::CalendarDate;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct Entry {
    pub id: String,
    pub date: CalendarDate,
    pub amount: i64,
    pub currency: String,
    pub description: String,
    pub category: Category,
    #[serde(flatten)]
    pub source: Source,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(tag = "source", rename_all = "lowercase")]
pub enum Source {
    Monzo { created: String, settled: Option<String>, merchant: Option<String> },
    Vesper,
}

impl Source {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Monzo { .. } => "monzo",
            Self::Vesper => "vesper",
        }
    }
}

impl Entry {
    pub fn is_purchase(&self) -> bool {
        match &self.source {
            Source::Monzo { merchant, .. } => self.amount < 0 && merchant.is_some(),
            Source::Vesper => self.amount < 0,
        }
    }
}

/// The categories of the owner's own ledger. Purchases from a bank are sorted into the same ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Groceries,
    EatingOut,
    MealDeal,
    Coffee,
    Travel,
    Subscriptions,
    Transport,
    Shopping,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct Spending {
    pub date: CalendarDate,
    pub days: Vec<SpendingDay>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct SpendingDay {
    pub date: CalendarDate,
    pub categories: Vec<CategoryCount>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct CategoryCount {
    pub category: Category,
    pub count: u32,
}

/// What a calendar month cost, for the owner only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct MonthSpending {
    pub start: CalendarDate,
    pub categories: Vec<CategorySpending>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct CategorySpending {
    pub category: Category,
    /// Pence.
    pub amount: i64,
    pub count: u32,
}

impl MonthSpending {
    pub fn of(entries: &[Entry]) -> Vec<Self> {
        let mut months: BTreeMap<CalendarDate, BTreeMap<Category, CategorySpending>> = BTreeMap::new();
        for entry in entries.iter().filter(|entry| entry.is_purchase()) {
            let month = months.entry(entry.date.month()).or_default();
            let spending = month.entry(entry.category).or_insert(CategorySpending {
                category: entry.category,
                amount: 0,
                count: 0,
            });
            spending.amount -= entry.amount;
            spending.count += 1;
        }
        months
            .into_iter()
            .map(|(start, categories)| Self { start, categories: categories.into_values().collect() })
            .collect()
    }
}

impl Spending {
    pub fn of(date: CalendarDate, entries: &[Entry]) -> Self {
        let mut days: BTreeMap<&CalendarDate, Vec<&Entry>> = BTreeMap::new();
        for entry in entries.iter().filter(|entry| entry.is_purchase()) {
            days.entry(&entry.date).or_default().push(entry);
        }
        let days = days
            .into_iter()
            .map(|(date, entries)| SpendingDay { date: date.clone(), categories: count(&entries) })
            .collect();
        Self { date, days }
    }
}

fn count(entries: &[&Entry]) -> Vec<CategoryCount> {
    let mut counts: Vec<CategoryCount> = Vec::new();
    for category in entries.iter().map(|entry| entry.category) {
        match counts.iter_mut().find(|counted| counted.category == category) {
            Some(counted) => counted.count += 1,
            None => counts.push(CategoryCount { category, count: 1 }),
        }
    }
    counts.sort_by_key(|c| (std::cmp::Reverse(c.count), c.category));
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(source: Source, date: &str, amount: i64, category: Category) -> Entry {
        Entry {
            id: "1".into(),
            date: CalendarDate::try_from(date.to_owned()).unwrap(),
            amount,
            currency: "GBP".into(),
            description: "Secret".into(),
            category,
            source,
        }
    }

    fn monzo(date: &str, amount: i64, merchant: Option<&str>, category: Category) -> Entry {
        let created = format!("{date}T12:00:00.000Z");
        let source = Source::Monzo { created, settled: None, merchant: merchant.map(Into::into) };
        entry(source, date, amount, category)
    }

    fn entries() -> Vec<Entry> {
        vec![
            monzo("2026-12-27", -510, Some("Secret"), Category::EatingOut),
            monzo("2026-12-27", -280, Some("Secret"), Category::Transport),
            monzo("2026-12-27", -5_000, None, Category::Other),
            monzo("2026-12-27", 900, Some("Secret"), Category::Shopping),
            entry(Source::Vesper, "2026-12-27", -340, Category::EatingOut),
            entry(Source::Vesper, "2026-12-27", 340, Category::Coffee),
            entry(Source::Vesper, "2026-11-30", -900, Category::Groceries),
        ]
    }

    #[test]
    fn counts() {
        let date = CalendarDate::try_from("2026-12-27".to_owned()).unwrap();
        assert_eq!(
            serde_json::to_string(&Spending::of(date, &entries())).unwrap(),
            r#"{"date":"2026-12-27","days":[{"date":"2026-11-30","categories":[{"category":"groceries","count":1}]},{"date":"2026-12-27","categories":[{"category":"eating_out","count":2},{"category":"transport","count":1}]}]}"#
        );
    }

    #[test]
    fn months() {
        assert_eq!(
            serde_json::to_string(&MonthSpending::of(&entries())).unwrap(),
            r#"[{"start":"2026-11-01","categories":[{"category":"groceries","amount":900,"count":1}]},{"start":"2026-12-01","categories":[{"category":"eating_out","amount":850,"count":2},{"category":"transport","amount":280,"count":1}]}]"#
        );
    }

    #[test]
    fn source_fields() {
        let row = r#"{"id":"1","date":"2026-12-27","amount":-1,"currency":"GBP","description":"","category":"other",
            "source":"SOURCE","created":null,"settled":null,"merchant":null}"#;
        let read = |source| serde_json::from_str::<Entry>(&row.replace("SOURCE", source));
        assert_eq!(read("vesper").unwrap().source, Source::Vesper);
        assert!(read("monzo").is_err());
        assert!(read("other").is_err());
        let monzo = monzo("2026-12-27", -1, None, Category::Other);
        assert_eq!(serde_json::to_value(monzo).unwrap()["source"], "monzo");
    }
}
