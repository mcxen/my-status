use protocol::{CalendarDate, Period};
use serde::Deserialize;
use worker::{Env, Request};

use crate::{
    answer::{Refusal, query},
    clock,
};

const DEFAULT_DAYS: i64 = 30;

#[derive(Deserialize)]
struct PeriodQuery {
    from: Option<CalendarDate>,
    to: Option<CalendarDate>,
}

pub fn read(req: &Request, env: &Env) -> std::result::Result<Period, Refusal> {
    let PeriodQuery { from, to } = query(req)?;
    let to = match to {
        Some(date) => date,
        None => clock::local_date(env, clock::now())?,
    };
    let from = match from {
        Some(date) => date,
        None => clock::days_before(&to, DEFAULT_DAYS - 1)?,
    };
    let period = Period { from, to };
    period.check().map_err(|refused| Refusal::new(400, refused.0))?;
    Ok(period)
}
