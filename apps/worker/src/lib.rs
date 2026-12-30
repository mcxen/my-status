mod account;
mod ai;
mod answer;
mod clock;
mod health;
mod http;
mod ledger;
mod period;
mod presence;
mod routes;
mod services;
mod status;
mod store;

use worker::{
    Context, Env, Request, Response, Result, ScheduleContext, ScheduledEvent, console_error, event,
};

const ORIGIN: &str = "https://my-status.imsalt.workers.dev";

#[event(fetch)]
async fn fetch(req: Request, env: Env, runtime: Context) -> Result<Response> {
    routes::run(req, env, runtime).await
}

#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _runtime: ScheduleContext) {
    if let Err(error) = ledger::monzo::sync(&env).await {
        console_error!("monzo sync: {error}");
    }
}
