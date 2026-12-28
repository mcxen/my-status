mod categories;
pub mod monzo;

use protocol::{CalendarDate, MonthSpending, Period, Section, Spending};
use worker::{Env, Request, Result};

use crate::{
    answer::{Reply, private, public},
    clock, period,
    routes::Context,
    store::{Coverage, Store},
};

// A calendar month fits in it.
const PURCHASE_DAYS: i64 = 31;

pub async fn purchases(_req: Request, ctx: Context) -> Reply {
    let store = Store::new(&ctx.env)?;
    let coverage = store.coverage().await?;
    let to = match last_complete_day(&ctx.env, &coverage)? {
        Some(date) if !coverage.hidden.contains(&Section::Spending) => date,
        _ => return public(&None::<Spending>),
    };
    let from = clock::days_before(&to, PURCHASE_DAYS - 1)?;
    let entries = store.ledger(&Period { from, to: to.clone() }).await?;
    public(&Some(Spending::of(to, &entries)))
}

pub async fn entries(req: Request, ctx: Context) -> Reply {
    let period = period::read(&req, &ctx.env)?;
    private(&Store::new(&ctx.env)?.ledger(&period).await?)
}

pub async fn spending(req: Request, ctx: Context) -> Reply {
    let period = period::read(&req, &ctx.env)?;
    private(&MonthSpending::of(&Store::new(&ctx.env)?.ledger(&period).await?))
}

// An import covers the day before it in full. Without one, the ledger is as complete as it was entered.
fn last_complete_day(env: &Env, coverage: &Coverage) -> Result<Option<CalendarDate>> {
    if let Some(at) = coverage.synced_at {
        return clock::local_date(env, at - clock::DAY).map(Some);
    }
    let yesterday = clock::local_date(env, clock::now() - clock::DAY)?;
    Ok(coverage.last_entry.clone().map(|last| last.min(yesterday)))
}
