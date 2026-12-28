use std::collections::{BTreeMap, BTreeSet};

use protocol::{CalendarDate, Category, Entry, Period, Section, Source};
use serde::Deserialize;
use worker::{Error, Result};

use super::{HIDDEN, Store, json, name, sections, text};

pub struct Coverage {
    pub hidden: BTreeSet<Section>,
    pub synced_at: Option<i64>,
    pub last_entry: Option<CalendarDate>,
}

#[derive(Deserialize)]
struct SyncRow {
    synced_at: Option<i64>,
}

#[derive(Deserialize)]
struct DateRow {
    date: CalendarDate,
}

#[derive(Deserialize)]
struct CategorisedRow {
    id: String,
    category: Category,
}

impl Store {
    pub async fn coverage(&self) -> Result<Coverage> {
        let results = self
            .0
            .batch(vec![
                self.0.prepare(HIDDEN),
                self.0.prepare("SELECT synced_at FROM monzo"),
                self.0.prepare("SELECT date FROM ledger ORDER BY date DESC LIMIT 1"),
            ])
            .await?;
        let [hidden, monzo, last] = &results[..] else {
            return Err(Error::RustError("D1 answered with another number of results".into()));
        };
        Ok(Coverage {
            hidden: sections(hidden.results()?),
            synced_at: monzo.results::<SyncRow>()?.pop().and_then(|row| row.synced_at),
            last_entry: last.results::<DateRow>()?.pop().map(|row| row.date),
        })
    }

    pub async fn ledger(&self, period: &Period) -> Result<Vec<Entry>> {
        self.0
            .prepare("SELECT * FROM ledger WHERE date BETWEEN ? AND ? ORDER BY date DESC, created DESC")
            .bind(&[period.from.as_str().into(), period.to.as_str().into()])?
            .all()
            .await?
            .results()
    }

    pub async fn last_date_before_monzo(&self) -> Result<Option<CalendarDate>> {
        self.0
            .prepare("SELECT max(date) AS date FROM ledger WHERE source <> 'monzo'")
            .first(Some("date"))
            .await
    }

    pub async fn monzo_categories(
        &self,
        ids: impl Iterator<Item = &str>,
    ) -> Result<BTreeMap<String, Category>> {
        let rows: Vec<CategorisedRow> = self
            .0
            .prepare(
                "SELECT id, category FROM ledger
                 WHERE source = 'monzo' AND id IN (SELECT value FROM json_each(?))",
            )
            .bind(&[json(&ids.collect::<Vec<_>>())?])?
            .all()
            .await?
            .results()?;
        Ok(rows.into_iter().map(|row| (row.id, row.category)).collect())
    }

    pub async fn import(&self, entries: &[Entry]) -> Result<()> {
        if entries.is_empty() {
            return Ok(());
        }
        let statements = entries
            .iter()
            .map(|entry| {
                let (created, settled, merchant) = match &entry.source {
                    Source::Monzo { created, settled, merchant } => {
                        (Some(created.as_str()), settled.as_deref(), merchant.as_deref())
                    }
                    Source::Vesper => (None, None, None),
                };
                self.0
                    .prepare(
                        "INSERT INTO ledger
                         (source, id, date, amount, currency, description, category, created, settled, merchant)
                         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                         ON CONFLICT (source, id) DO UPDATE SET date = excluded.date,
                         amount = excluded.amount, currency = excluded.currency,
                         description = excluded.description,
                         created = excluded.created, settled = excluded.settled, merchant = excluded.merchant
                         WHERE (amount, description, settled, merchant)
                         IS NOT (excluded.amount, excluded.description, excluded.settled, excluded.merchant)",
                    )
                    .bind(&[
                        entry.source.name().into(),
                        entry.id.as_str().into(),
                        entry.date.as_str().into(),
                        (entry.amount as f64).into(),
                        entry.currency.as_str().into(),
                        entry.description.as_str().into(),
                        name(&entry.category)?,
                        text(created),
                        text(settled),
                        text(merchant),
                    ])
            })
            .collect::<Result<Vec<_>>>()?;
        self.0.batch(statements).await?;
        Ok(())
    }
}
