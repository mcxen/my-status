use std::{cell::RefCell, time::Duration};

use protocol::{PresenceClearRequest, PresenceProjection, PresenceRequest, PresenceState};
use serde::Serialize;
use worker::{
    Delay, DurableObject, Env, Error, Method, Request, RequestInit, Response, Result, State, Stub,
    durable_object,
};

use crate::{
    answer::{BODY_LIMIT, Refusal, Reply, body, done, unprocessable},
    clock,
    routes::Context,
};

// Holds the current presence in memory only: nothing is written, so there is no history to leak.
#[durable_object]
pub struct Live {
    state: State,
    current: RefCell<Current>,
}

#[derive(Default)]
struct Current {
    sequence: u64,
    expires: i64,
    projection: Option<PresenceProjection>,
}

impl Current {
    // A snapshot that arrives late must not bring back what a newer clear removed.
    fn accept(&mut self, sequence: u64) -> bool {
        let newer = sequence > self.sequence;
        if newer {
            self.sequence = sequence;
        }
        newer
    }

    fn projection(&self, now: i64) -> Option<&PresenceProjection> {
        self.projection.as_ref().filter(|_| self.expires > now)
    }
}

impl DurableObject for Live {
    fn new(state: State, _env: Env) -> Self {
        Self { state, current: RefCell::new(Current::default()) }
    }

    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let now = clock::now();
        match req.method() {
            Method::Put => {
                let PresenceRequest { meta, data } = req.json().await?;
                let mut current = self.current.borrow_mut();
                if !current.accept(meta.sequence) {
                    return Response::error("Stale sequence", 409);
                }
                let lease = data.lease.seconds();
                current.expires = now + i64::from(lease) * 1000;
                // An object with nothing pending loses its memory after 10 idle seconds.
                self.state.wait_until(Delay::from(Duration::from_secs(lease.into())));
                current.projection = Some(PresenceProjection {
                    availability: data.availability,
                    updated_at: clock::timestamp(now),
                    expires_at: clock::timestamp(current.expires),
                    application: data.application,
                    media: data.media,
                    load: data.load,
                });
                Response::empty()
            }
            Method::Post => {
                let PresenceClearRequest { meta, .. } = req.json().await?;
                let mut current = self.current.borrow_mut();
                if !current.accept(meta.sequence) {
                    return Response::error("Stale sequence", 409);
                }
                current.projection = None;
                Response::empty()
            }
            _ => Response::from_json(&PresenceState {
                projection: self.current.borrow().projection(now).cloned(),
            }),
        }
    }
}

fn stub(env: &Env) -> Result<Stub> {
    env.durable_object("LIVE")?.get_by_name("owner")
}

pub async fn read(env: &Env) -> Result<PresenceState> {
    stub(env)?.fetch_with_str("https://live/").await?.json().await
}

pub async fn put(mut req: Request, ctx: Context) -> Reply {
    let request: PresenceRequest = body(&mut req, BODY_LIMIT).await?;
    request.data.check().map_err(unprocessable)?;
    write(&ctx.env, Method::Put, &request).await
}

pub async fn clear(mut req: Request, ctx: Context) -> Reply {
    let request: PresenceClearRequest = body(&mut req, BODY_LIMIT).await?;
    write(&ctx.env, Method::Post, &request).await
}

async fn write(env: &Env, method: Method, request: &impl Serialize) -> Reply {
    let body = serde_json::to_string(request).map_err(Error::from)?;
    let mut init = RequestInit::new();
    init.with_method(method).with_body(Some(body.into()));
    let request = Request::new_with_init("https://live/", &init)?;
    match stub(env)?.fetch_with_request(request).await?.status_code() {
        200 => done(),
        409 => Err(Refusal::new(409, "Stale sequence")),
        status => Err(Error::RustError(format!("the presence object answered {status}")).into()),
    }
}

#[cfg(test)]
mod tests {
    use protocol::Availability;

    use super::*;

    #[test]
    fn expired_lease() {
        let current = Current {
            sequence: 1,
            expires: 2_000,
            projection: Some(PresenceProjection {
                availability: Availability::Idle,
                updated_at: String::new(),
                expires_at: String::new(),
                application: None,
                media: None,
                load: None,
            }),
        };
        assert!(current.projection(1_999).is_some());
        assert!(current.projection(2_000).is_none());
    }

    #[test]
    fn late_snapshot() {
        let mut current = Current::default();
        assert!(current.accept(2));
        assert!(!current.accept(1));
        assert!(!current.accept(2));
        assert!(current.accept(3));
    }
}
