use protocol::{CATEGORY_TYPES, HealthRecords, HeartRate, QUANTITY_TYPES, WORKOUT_TYPE};
use serde::Deserialize;
use worker::Request;

use crate::{
    answer::{BODY_LIMIT, Refusal, Reply, body, done, private, public, query, unprocessable},
    period,
    routes::Context,
    store::Store,
};

// Every type of 50 days comes to about 1 MB, and D1 takes at most 2 MB in one value.
const RECORDS_LIMIT: usize = 2_000_000;

#[derive(Deserialize)]
struct RecordsQuery {
    r#type: Option<String>,
}

pub async fn history(_req: Request, ctx: Context) -> Reply {
    public(&Store::new(&ctx.env)?.health().await?)
}

pub async fn types(_req: Request, ctx: Context) -> Reply {
    private(&Store::new(&ctx.env)?.health_types().await?)
}

pub async fn records(req: Request, ctx: Context) -> Reply {
    let period = period::read(&req, &ctx.env)?;
    let RecordsQuery { r#type } = query(&req)?;
    if r#type.as_deref().is_some_and(|name| !is_type(name)) {
        return Err(Refusal::new(400, "Unknown type"));
    }
    private(&Store::new(&ctx.env)?.health_records(&period, r#type.as_deref()).await?)
}

pub async fn put_records(mut req: Request, ctx: Context) -> Reply {
    let records: HealthRecords = body(&mut req, RECORDS_LIMIT).await?;
    records.check().map_err(unprocessable)?;
    Store::new(&ctx.env)?.replace_health(&records).await?;
    done()
}

pub async fn heart_rate(_req: Request, ctx: Context) -> Reply {
    private(&Store::new(&ctx.env)?.heart_rate().await?)
}

pub async fn put_heart_rate(mut req: Request, ctx: Context) -> Reply {
    let day: HeartRate = body(&mut req, BODY_LIMIT).await?;
    day.check().map_err(unprocessable)?;
    Store::new(&ctx.env)?.replace_heart_rate(&day).await?;
    done()
}

fn is_type(name: &str) -> bool {
    let known = QUANTITY_TYPES.iter().map(|kind| kind.identifier);
    known
        .chain(CATEGORY_TYPES.iter().map(|kind| kind.identifier))
        .chain([WORKOUT_TYPE])
        .any(|kind| kind == name)
}
