use protocol::{Problem, Refused};
use serde::{Serialize, de::DeserializeOwned};
use worker::{Error, Request, Response, ResponseBuilder, Result, console_error};

use crate::ORIGIN;

pub const BODY_LIMIT: usize = 16 * 1024;

pub type Reply = std::result::Result<Response, Refusal>;

pub struct Refusal {
    status: u16,
    reason: String,
}

impl Refusal {
    pub fn new(status: u16, reason: impl Into<String>) -> Self {
        Self { status, reason: reason.into() }
    }

    pub fn unauthorized() -> Self {
        Self::new(401, "Unauthorized")
    }

    pub fn bad_gateway(source: &str, error: &Error) -> Self {
        console_error!("{source}: {error}");
        Self::new(502, "Bad gateway")
    }

    pub fn response(self) -> Result<Response> {
        let mut builder =
            ResponseBuilder::new().with_status(self.status).with_header("cache-control", "no-store")?;
        if self.status == 401 {
            builder = builder.with_header(
                "www-authenticate",
                &format!("Bearer resource_metadata=\"{ORIGIN}/.well-known/oauth-protected-resource\""),
            )?;
        }
        builder.from_json(&Problem { error: self.reason })
    }
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        console_error!("{error}");
        Self::new(500, "Internal error")
    }
}

pub async fn answer(reply: impl Future<Output = Reply>) -> Result<Response> {
    reply.await.or_else(Refusal::response)
}

pub fn private(body: &impl Serialize) -> Reply {
    Ok(ResponseBuilder::new().with_header("cache-control", "no-store")?.from_json(body)?)
}

pub fn kept(body: &impl Serialize, seconds: u32) -> Reply {
    let mut response = public(body)?;
    response.headers_mut().set("cache-control", &format!("public, max-age={seconds}"))?;
    Ok(response)
}

/// The same for everyone, so any site may read it.
pub fn public(body: &impl Serialize) -> Reply {
    let mut response = private(body)?;
    response.headers_mut().set("access-control-allow-origin", "*")?;
    Ok(response)
}

pub fn done() -> Reply {
    Ok(Response::empty()?.with_status(204))
}

pub fn query<T: DeserializeOwned>(req: &Request) -> std::result::Result<T, Refusal> {
    req.query().map_err(|error| Refusal::new(400, error.to_string()))
}

pub async fn body<T: DeserializeOwned>(req: &mut Request, limit: usize) -> std::result::Result<T, Refusal> {
    let text = req.text().await?;
    if text.len() > limit {
        return Err(Refusal::new(413, "Body too large"));
    }
    serde_json::from_str(&text).map_err(|error| Refusal::new(400, error.to_string()))
}

pub fn unprocessable(refused: Refused) -> Refusal {
    Refusal::new(422, refused.0)
}
