use std::collections::BTreeMap;

use protocol::{CalendarDate, PoundRate, Rates};
use worker::{Env, Error, Result};

use crate::http;

const RATE_DAYS: &str = "30";
const COLUMNS: &str = "KEY,FREQ,CURRENCY,CURRENCY_DENOM,EXR_TYPE,EXR_SUFFIX,TIME_PERIOD,OBS_VALUE";

pub async fn read(env: &Env) -> Result<Rates> {
    let query =
        http::query(&[("lastNObservations", RATE_DAYS), ("detail", "dataonly"), ("format", "csvdata")])?;
    let csv = http::ok(http::get(&format!("{}?{query}", env.var("RATES")?), None).await?)?.text().await?;
    let days = pound_rates(&csv).ok_or_else(|| Error::RustError("unexpected exchange rates".into()))?;
    Ok(Rates { days })
}

// The European Central Bank quotes every currency against the euro.
fn pound_rates(csv: &str) -> Option<Vec<PoundRate>> {
    let mut lines = csv.lines();
    if lines.next()? != COLUMNS {
        return None;
    }
    let mut per_euro: BTreeMap<CalendarDate, BTreeMap<&str, f64>> = BTreeMap::new();
    for line in lines.filter(|line| !line.is_empty()) {
        let cells: Vec<&str> = line.split(',').collect();
        let [_, _, currency, _, _, _, date, value] = cells[..] else { return None };
        let value: f64 = value.parse().ok().filter(|value: &f64| value.is_finite() && *value > 0.0)?;
        per_euro.entry(date.to_owned().try_into().ok()?).or_default().insert(currency, value);
    }
    let days = per_euro.into_iter().map(|(date, units)| {
        let pound = units.get("GBP")?;
        let rate = |units: f64| (units / pound * 10_000.0).round() / 10_000.0;
        Some(PoundRate { date, cny: rate(*units.get("CNY")?), usd: rate(*units.get("USD")?), eur: rate(1.0) })
    });
    days.collect::<Option<Vec<_>>>().filter(|days| !days.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn csv(rows: &[&str]) -> String {
        let rows = rows.iter().map(|row| {
            let (currency, rest) = row.split_once(',').unwrap();
            format!("EXR.D.{currency}.EUR.SP00.A,D,{currency},EUR,SP00,A,{rest}\r\n")
        });
        format!("{COLUMNS}\r\n{}", rows.collect::<String>())
    }

    #[test]
    fn cross_rates() {
        let text = csv(&["CNY,2026-12-28,7.1355", "GBP,2026-12-28,0.83538", "USD,2026-12-28,1.0677"]);
        let days = pound_rates(&text).unwrap();
        assert_eq!(days.len(), 1);
        assert_eq!((days[0].cny, days[0].usd, days[0].eur), (8.5416, 1.2781, 1.1971));
    }

    #[test]
    fn unexpected_rates() {
        for text in [
            String::new(),
            format!("{COLUMNS}\n"),
            "KEY,VALUE\n1,2".into(),
            csv(&["CNY,2026-12-28,7.1355", "USD,2026-12-28,1.0677"]),
            csv(&["CNY,2026-12-28,NaN"]),
            csv(&["GBP,2026-12-28,0"]),
            csv(&["GBP,yesterday,0.8"]),
        ] {
            assert_eq!(pound_rates(&text), None, "{text}");
        }
    }
}
