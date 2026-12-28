//! Numbers of other services, asked by the server so a visitor's browser contacts no third party.

mod quotas;
mod rates;

use protocol::{Balance, Quotas, Section};
use worker::Request;

use crate::{
    account,
    answer::{Refusal, Reply, private, public},
    http,
    routes::Context,
    store::Store,
};

pub async fn rates(_req: Request, ctx: Context) -> Reply {
    let address = ctx.env.var("RATES")?.to_string();
    match http::cached(&address, 3_600, rates::read(&ctx.env)).await {
        Ok(rates) => public(&rates),
        Err(error) => Err(Refusal::bad_gateway("rates", &error)),
    }
}

pub async fn quotas(req: Request, ctx: Context) -> Reply {
    if Store::new(&ctx.env)?.hidden().await?.contains(&Section::Quotas) {
        return public(&None::<Quotas>);
    }
    let address = req.url()?.join("/api/quotas").map_err(worker::Error::from)?;
    public(&http::cached(address.as_str(), 300, async { Ok(quotas::read(&ctx.env).await) }).await?)
}

pub async fn balance(req: Request, ctx: Context) -> Reply {
    let hidden = Store::new(&ctx.env)?.hidden().await?.contains(&Section::Balance);
    if !account::is_owner(&req, &ctx.env).await? && hidden {
        return private(&None::<Vec<Balance>>);
    }
    let address = req.url()?.join("/api/balance").map_err(worker::Error::from)?;
    match http::cached(address.as_str(), 300, quotas::balance(&ctx.env)).await {
        Ok(balance) => private(&balance),
        Err(error) => Err(Refusal::bad_gateway("balance", &error)),
    }
}
