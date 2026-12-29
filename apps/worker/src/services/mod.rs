//! What other services know, asked by the server so a visitor's browser contacts no third party.

mod map;
mod quotas;
mod rates;

use protocol::{Balance, PlaceMap, Quotas, Section};
use worker::Request;

use crate::{
    account,
    answer::{Refusal, Reply, kept, private, public},
    clock, http,
    routes::Context,
    store::{Settings, Store},
};

const RATES_SECONDS: u32 = 3_600;

pub async fn map(req: Request, ctx: Context) -> Reply {
    let Settings { hidden, place, .. } = Store::new(&ctx.env)?.settings(clock::now()).await?;
    let Some(place) = place.filter(|_| !hidden.contains(&Section::Place)) else {
        return public(&None::<PlaceMap>);
    };
    let cell = format!("/api/map/{}/{}", place.latitude, place.longitude);
    let address = req.url()?.join(&cell).map_err(worker::Error::from)?;
    match http::cached(address.as_str(), 604_800, map::draw(&ctx.env, &place)).await {
        Ok(map) => public(&map),
        Err(error) => Err(Refusal::bad_gateway("map", &error)),
    }
}

pub async fn rates(_req: Request, ctx: Context) -> Reply {
    let address = ctx.env.var("RATES")?.to_string();
    match http::cached(&address, RATES_SECONDS, rates::read(&ctx.env)).await {
        Ok(rates) => kept(&rates, RATES_SECONDS),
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
