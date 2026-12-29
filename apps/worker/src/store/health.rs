use std::collections::BTreeMap;

use protocol::{
    CATEGORY_TYPES, CalendarDate, CategoryTotal, HealthDay, HealthHistory, HealthMonth, HealthRecord,
    HealthRecords, HealthType, Period, QUANTITY_TYPES, SLEEP_TYPE, Section, SleepNight, Statistics,
    WORKOUT_TYPE,
};
use serde::Deserialize;
use wasm_bindgen::JsValue;
use worker::{Error, Result};

use super::{HIDDEN, Store, json, sections, text};

const HEALTH_DAYS: u32 = 371;
const PUBLIC_NIGHTS: u32 = 14;

#[derive(Deserialize)]
struct DayRow {
    date: CalendarDate,
    step_count: Option<f64>,
    asleep_minutes: Option<f64>,
    apple_exercise_minutes: Option<f64>,
}

#[derive(Deserialize)]
struct MonthRow {
    start: CalendarDate,
    step_count: Option<f64>,
    asleep_minutes: Option<f64>,
    apple_exercise_minutes: Option<f64>,
}

#[derive(Deserialize)]
struct NightRow {
    date: CalendarDate,
    spans: String,
}

#[derive(Deserialize)]
struct TypeRow {
    identifier: String,
    first: CalendarDate,
    last: CalendarDate,
    days: u32,
}

#[derive(Deserialize)]
struct QuantityRow {
    r#type: String,
    date: CalendarDate,
    sum: Option<f64>,
    average: Option<f64>,
    minimum: Option<f64>,
    maximum: Option<f64>,
}

#[derive(Deserialize)]
struct CategoryRow {
    r#type: String,
    date: CalendarDate,
    value: i32,
    count: u32,
    minutes: f64,
}

impl Store {
    pub async fn health(&self) -> Result<Option<HealthHistory>> {
        let results = self
            .0
            .batch(vec![
                self.0.prepare(HIDDEN),
                self.0.prepare(format!(
                    "SELECT * FROM (SELECT * FROM health_day ORDER BY date DESC LIMIT {HEALTH_DAYS}) ORDER BY date"
                )),
                self.0.prepare(
                    "SELECT substr(date, 1, 7) || '-01' AS start, avg(step_count) AS step_count,
                     avg(asleep_minutes) AS asleep_minutes, avg(apple_exercise_minutes) AS apple_exercise_minutes
                     FROM health_day GROUP BY start ORDER BY start",
                ),
                self.0.prepare(format!(
                    "SELECT * FROM (SELECT * FROM health_night ORDER BY date DESC LIMIT {PUBLIC_NIGHTS})
                     ORDER BY date"
                )),
                self.0.prepare("SELECT * FROM heart_rate ORDER BY start"),
            ])
            .await?;
        let [hidden, days, months, nights, heart_rate] = &results[..] else {
            return Err(Error::RustError("D1 answered with another number of results".into()));
        };
        let days: Vec<_> = days
            .results::<DayRow>()?
            .into_iter()
            .map(|r| HealthDay::rounded(r.date, r.step_count, r.asleep_minutes, r.apple_exercise_minutes))
            .collect();
        if days.is_empty() || sections(hidden.results()?).contains(&Section::Health) {
            return Ok(None);
        }
        let months = months
            .results::<MonthRow>()?
            .into_iter()
            .map(|r| HealthMonth::rounded(r.start, r.step_count, r.asleep_minutes, r.apple_exercise_minutes))
            .collect();
        let nights = nights.results()?.into_iter().map(sleep_night).collect::<Result<_>>()?;
        Ok(Some(HealthHistory { days, months, nights, heart_rate: heart_rate.results()? }))
    }

    pub async fn health_types(&self) -> Result<Vec<HealthType>> {
        let rows: Vec<TypeRow> = self
            .0
            .prepare(
                "SELECT type AS identifier, min(date) AS first, max(date) AS last, count(DISTINCT date) AS days
                 FROM (SELECT type, date FROM health_quantity UNION ALL SELECT type, date FROM health_category)
                 GROUP BY type ORDER BY type",
            )
            .all()
            .await?
            .results()?;
        Ok(rows
            .into_iter()
            .map(|TypeRow { identifier, first, last, days }| {
                let kind = QUANTITY_TYPES.iter().find(|kind| kind.identifier == identifier);
                HealthType { unit: kind.map(|kind| kind.unit.into()), identifier, first, last, days }
            })
            .collect())
    }

    pub async fn health_records(&self, period: &Period, kind: Option<&str>) -> Result<HealthRecords> {
        let read = |table: &str| {
            self.0
                .prepare(format!(
                    "SELECT * FROM {table} WHERE date BETWEEN ?1 AND ?2 AND type = ifnull(?3, type)"
                ))
                .bind(&[period.from.as_str().into(), period.to.as_str().into(), text(kind)])
        };
        let nights = self
            .0
            .prepare("SELECT * FROM health_night WHERE date BETWEEN ?1 AND ?2 AND ?3 = ifnull(?4, ?3)")
            .bind(&[period.from.as_str().into(), period.to.as_str().into(), SLEEP_TYPE.into(), text(kind)])?;
        let results = self.0.batch(vec![read("health_quantity")?, read("health_category")?, nights]).await?;
        let [quantities, categories, nights] = &results[..] else {
            return Err(Error::RustError("D1 answered with another number of results".into()));
        };
        let mut days: BTreeMap<CalendarDate, HealthRecord> = BTreeMap::new();
        for row in quantities.results::<QuantityRow>()? {
            let statistics = match row {
                QuantityRow { sum: Some(sum), .. } => Statistics::Cumulative { sum },
                QuantityRow {
                    average: Some(average),
                    minimum: Some(minimum),
                    maximum: Some(maximum),
                    ..
                } => Statistics::Discrete { average, minimum, maximum },
                _ => return Err(Error::RustError(format!("{} without statistics", row.r#type))),
            };
            days.entry(row.date).or_insert_with_key(empty_record).quantities.insert(row.r#type, statistics);
        }
        for CategoryRow { r#type, date, value, count, minutes } in categories.results()? {
            let day = days.entry(date).or_insert_with_key(empty_record);
            day.categories.entry(r#type).or_default().push(CategoryTotal { value, count, minutes });
        }
        for row in nights.results()? {
            let SleepNight { date, spans } = sleep_night(row)?;
            days.entry(date).or_insert_with_key(empty_record).night = spans;
        }
        Ok(HealthRecords { days: days.into_values().collect() })
    }

    pub async fn replace_health(&self, upload: &HealthRecords) -> Result<()> {
        let (Some(first), Some(last)) = (upload.days.first(), upload.days.last()) else {
            return Err(Error::RustError("an upload without days".into()));
        };
        let quantities = json(&QUANTITY_TYPES.iter().map(|kind| kind.identifier).collect::<Vec<_>>())?;
        let categories = json(
            &CATEGORY_TYPES.iter().map(|kind| kind.identifier).chain([WORKOUT_TYPE]).collect::<Vec<_>>(),
        )?;
        let days = json(&upload.days)?;
        let (first, last): (JsValue, JsValue) = (first.date.as_str().into(), last.date.as_str().into());
        let old = |table: &str| {
            self.0.prepare(format!(
                "DELETE FROM {table} WHERE type IN (SELECT value FROM json_each(?)) AND date BETWEEN ? AND ?"
            ))
        };
        self.0
            .batch(vec![
                old("health_quantity").bind(&[quantities, first.clone(), last.clone()])?,
                old("health_category").bind(&[categories, first.clone(), last.clone()])?,
                self.0
                    .prepare("DELETE FROM health_night WHERE date BETWEEN ? AND ?")
                    .bind(&[first, last])?,
                self.0
                    .prepare(
                        "INSERT INTO health_quantity (type, date, sum, average, minimum, maximum)
                         SELECT kind.key, day.value ->> 'date', kind.value ->> 'sum', kind.value ->> 'average',
                         kind.value ->> 'minimum', kind.value ->> 'maximum'
                         FROM json_each(?) AS day, json_each(day.value, '$.quantities') AS kind",
                    )
                    .bind(std::slice::from_ref(&days))?,
                self.0
                    .prepare(
                        "INSERT INTO health_category (type, date, value, count, minutes)
                         SELECT kind.key, day.value ->> 'date', total.value ->> 'value', total.value ->> 'count',
                         total.value ->> 'minutes'
                         FROM json_each(?) AS day, json_each(day.value, '$.categories') AS kind,
                         json_each(kind.value) AS total",
                    )
                    .bind(std::slice::from_ref(&days))?,
                self.0
                    .prepare(
                        "INSERT INTO health_night (date, spans)
                         SELECT day.value ->> 'date', day.value -> 'night' FROM json_each(?) AS day
                         WHERE json_array_length(day.value, '$.night') > 0",
                    )
                    .bind(&[days])?,
            ])
            .await?;
        Ok(())
    }
}

fn sleep_night(NightRow { date, spans }: NightRow) -> Result<SleepNight> {
    Ok(SleepNight { date, spans: serde_json::from_str(&spans)? })
}

fn empty_record(date: &CalendarDate) -> HealthRecord {
    HealthRecord {
        date: date.clone(),
        quantities: BTreeMap::new(),
        categories: BTreeMap::new(),
        night: Vec::new(),
    }
}
