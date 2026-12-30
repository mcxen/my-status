mod token;

use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use protocol::DeviceSignIn;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use worker::{Env, Error, Headers, Request, Response, Result, console_log};

use crate::{
    answer::{Refusal, Reply, body, private, query},
    clock, http,
    routes::Context,
    store::Store,
};

const CLIENT_ID: &str = "my-status";
const SESSION: &str = "__Host-session";
const PENDING: &str = "__Host-sign-in";
const BROWSER_SECONDS: i64 = 30 * 24 * 60 * 60;
const DEVICE_SECONDS: i64 = 365 * 24 * 60 * 60;
const PENDING_SECONDS: i64 = 600;

const SIGN_IN_LIMIT: usize = 4 * 1024;

/// What an authorization server sends back with the browser (RFC 6749, 4.1.2).
#[derive(Deserialize)]
#[serde(untagged)]
pub enum SignInAnswer {
    Granted { code: String, state: String },
    Refused { error: String },
}

#[derive(Deserialize)]
struct Grant {
    access_token: String,
}

#[derive(Deserialize)]
struct User {
    sub: String,
}

pub async fn sign_in(req: Request, ctx: Context) -> Reply {
    let (state, verifier) = (random()?, random()?);
    let address = authorize(&ctx.env, &redirect_uri(&req)?, &state, &hash(&verifier))?;
    redirect(&address, &[cookie(PENDING, &format!("{state}.{verifier}"), PENDING_SECONDS)])
}

// my-auth sends the browser only to the addresses it knows for this client.
pub async fn device_sign_in(req: Request, ctx: Context) -> Reply {
    #[derive(Deserialize)]
    struct Query {
        redirect_uri: String,
        state: String,
        code_challenge: String,
    }
    let Query { redirect_uri, state, code_challenge } = query(&req)?;
    redirect(&authorize(&ctx.env, &redirect_uri, &state, &code_challenge)?, &[])
}

pub async fn open_device_session(mut req: Request, ctx: Context) -> Reply {
    let DeviceSignIn { code, verifier, redirect_uri } = body(&mut req, SIGN_IN_LIMIT).await?;
    private(&open_session(&ctx.env, &code, &verifier, &redirect_uri, DEVICE_SECONDS).await?)
}

pub async fn finish_sign_in(req: Request, ctx: Context) -> Reply {
    let (code, answered) = match query(&req)? {
        SignInAnswer::Granted { code, state } => (code, state),
        SignInAnswer::Refused { error } => {
            console_log!("sign-in refused: {error:?}");
            return redirect(&home(&req)?, &[cookie(PENDING, "", 0)]);
        }
    };
    let pending = read_cookie(&req, PENDING)?;
    let Some((state, verifier)) = pending.as_deref().and_then(|value| value.split_once('.')) else {
        return Err(Refusal::new(400, "Unknown or expired state"));
    };
    if state != answered {
        return Err(Refusal::new(400, "Unknown or expired state"));
    }
    let session = open_session(&ctx.env, &code, verifier, &redirect_uri(&req)?, BROWSER_SECONDS).await?;
    redirect(&home(&req)?, &[cookie(SESSION, &session, BROWSER_SECONDS), cookie(PENDING, "", 0)])
}

pub async fn passphrase_sign_in(mut req: Request, ctx: Context) -> Reply {
    #[derive(Deserialize)]
    struct Body { token: String }
    let Body { token } = body(&mut req, SIGN_IN_LIMIT).await?;
    let expected = ctx.env.secret("OWNER_TOKEN").map(|s| s.to_string()).unwrap_or_default();
    if expected.is_empty() || token != expected {
        return Err(Refusal::unauthorized());
    }
    let mut response = Response::empty()?;
    response.headers_mut().append("set-cookie", &cookie(SESSION, &token, BROWSER_SECONDS))?;
    Ok(response)
}

pub async fn sign_out(req: Request, ctx: Context) -> Reply {
    if let Some(Credential::Token(session) | Credential::Cookie(session)) = credential(&req)? {
        Store::new(&ctx.env)?.end_session(&hash(&session)).await?;
    }
    let mut response = Response::empty()?;
    response.headers_mut().append("set-cookie", &cookie(SESSION, "", 0))?;
    Ok(response)
}

// A wrong token is refused even where nobody needs one: its sender expects the answer for the owner.
pub async fn is_owner(req: &Request, env: &Env) -> std::result::Result<bool, Refusal> {
    // Shared owner passphrase (secret OWNER_TOKEN), for self-hosting without my-auth.
    if let Ok(secret) = env.secret("OWNER_TOKEN") {
        let expected = secret.to_string();
        if !expected.is_empty() {
            return match credential(req)? {
                Some(Credential::Token(token)) if token == expected => Ok(true),
                Some(Credential::Cookie(session)) if session == expected => Ok(true),
                Some(Credential::Token(_)) => Err(Refusal::unauthorized()),
                _ => Ok(false),
            };
        }
    }
    let (known, sent_token) = match credential(req)? {
        None => return Ok(false),
        Some(Credential::Cookie(session)) => (is_session(env, &session).await?, false),
        Some(Credential::Token(token)) if token.contains('.') => {
            let known = token::is_owner(&token, env).await;
            (known.map_err(|error| Refusal::bad_gateway("my-auth", &error))?, true)
        }
        Some(Credential::Token(session)) => (is_session(env, &session).await?, true),
    };
    if sent_token && !known { Err(Refusal::unauthorized()) } else { Ok(known) }
}

pub async fn require_owner(req: &Request, env: &Env) -> std::result::Result<(), Refusal> {
    if is_owner(req, env).await? { Ok(()) } else { Err(Refusal::unauthorized()) }
}

async fn is_session(env: &Env, session: &str) -> Result<bool> {
    Store::new(env)?.is_session(&hash(session), clock::now()).await
}

enum Credential {
    Cookie(String),
    Token(String),
}

fn credential(req: &Request) -> Result<Option<Credential>> {
    if let Some(header) = req.headers().get("authorization")? {
        let token = header.strip_prefix("Bearer ").unwrap_or_default();
        return Ok(Some(Credential::Token(token.into())));
    }
    Ok(read_cookie(req, SESSION)?.map(Credential::Cookie))
}

fn authorize(env: &Env, redirect_uri: &str, state: &str, challenge: &str) -> Result<String> {
    let query = http::query(&[
        ("response_type", "code"),
        ("client_id", CLIENT_ID),
        ("redirect_uri", redirect_uri),
        ("scope", "openid"),
        ("state", state),
        ("code_challenge", challenge),
        ("code_challenge_method", "S256"),
    ])?;
    Ok(format!("{}/oauth2/authorize?{query}", env.var("AUTH")?))
}

async fn open_session(
    env: &Env,
    code: &str,
    verifier: &str,
    redirect_uri: &str,
    seconds: i64,
) -> std::result::Result<String, Refusal> {
    let user = user(env, code, verifier, redirect_uri).await?;
    if user.sub != env.var("OWNER_ID")?.to_string() {
        return Err(Refusal::new(403, "This account does not own this page"));
    }
    let session = random()?;
    let now = clock::now();
    Store::new(env)?.add_session(&hash(&session), now + seconds * 1000, now).await?;
    Ok(session)
}

async fn user(
    env: &Env,
    code: &str,
    verifier: &str,
    redirect_uri: &str,
) -> std::result::Result<User, Refusal> {
    let auth = env.var("AUTH")?;
    let form = http::query(&[
        ("grant_type", "authorization_code"),
        ("client_id", CLIENT_ID),
        ("code", code),
        ("code_verifier", verifier),
        ("redirect_uri", redirect_uri),
    ])?;
    let answer = http::post_form(&format!("{auth}/oauth2/token"), form, None).await?;
    // The code was wrong, spent or expired (RFC 6749, 5.2).
    if matches!(answer.status_code(), 400 | 401) {
        return Err(Refusal::new(400, "The sign-in was refused"));
    }
    let read = async {
        let Grant { access_token } = http::ok(answer)?.json().await?;
        let user = http::get(&format!("{auth}/oauth2/userinfo"), Some(&access_token)).await?;
        http::ok(user)?.json().await
    };
    read.await.map_err(|error| Refusal::bad_gateway("my-auth", &error))
}

fn redirect_uri(req: &Request) -> Result<String> {
    Ok(req.url()?.join("/auth/callback")?.into())
}

pub fn home(req: &Request) -> Result<String> {
    Ok(req.url()?.join("/")?.into())
}

pub fn redirect(address: &str, cookies: &[String]) -> Reply {
    let headers = Headers::new();
    headers.set("location", address)?;
    headers.set("cache-control", "no-store")?;
    for cookie in cookies {
        headers.append("set-cookie", cookie)?;
    }
    Ok(Response::empty()?.with_status(302).with_headers(headers))
}

fn cookie(name: &str, value: &str, seconds: i64) -> String {
    format!("{name}={value}; Path=/; Max-Age={seconds}; HttpOnly; Secure; SameSite=Lax")
}

fn read_cookie(req: &Request, name: &str) -> Result<Option<String>> {
    let header = req.headers().get("cookie")?;
    Ok(header.and_then(|header| find_cookie(&header, name).map(Into::into)))
}

fn find_cookie<'a>(header: &'a str, name: &str) -> Option<&'a str> {
    header.split("; ").find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
}

pub fn random() -> Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|error| Error::RustError(error.to_string()))?;
    Ok(BASE64_URL_SAFE_NO_PAD.encode(bytes))
}

// Sessions are stored as hashes, so the table alone does not open one.
pub fn hash(secret: &str) -> String {
    BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(secret))
}

#[cfg(test)]
mod tests {
    use super::find_cookie;

    #[test]
    fn cookies() {
        let header = "a=1; __Host-session=x=y; b=2";
        assert_eq!(find_cookie(header, "__Host-session"), Some("x=y"));
        assert_eq!(find_cookie(header, "session"), None);
        assert_eq!(find_cookie(header, "__Host-sign-in"), None);
    }
}
