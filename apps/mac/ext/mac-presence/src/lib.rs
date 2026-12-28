#![cfg(target_os = "macos")]

mod rules;
mod watcher;

use device::{SendError, SignIn, session};
use nsh_core::prelude::*;
use protocol::DEVICE_SCHEME;

const SERVER: &str = "https://status.kawa.ee";

#[native_module("mac-presence")]
fn native(registry: &mut Registry) {
    registry.module::<MacPresence>();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum PresenceStatus {
    Shared,
    NotListed,
    Away,
    Paused,
    SignedOut,
    NotOwner,
    BadList,
    Unreachable,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum SignInResult {
    SignedIn,
    Refused,
    NotOwner,
    Unreachable,
}

/// Tells the status page which listed app, site and song are in use on this Mac.
#[module]
pub struct MacPresence;

#[module]
impl MacPresence {
    /// Starts reading and sending. Later calls only change whether it is paused.
    pub async fn start(paused: bool) -> Result<(), String> {
        mac::request_access();
        watcher::start(paused)
    }

    /// What the last reading led to.
    pub async fn status() -> PresenceStatus {
        watcher::status()
    }

    /// Stops sending until it is called with `false`, and clears the page.
    pub async fn set_paused(paused: bool) {
        watcher::set_paused(paused);
    }

    /// Clears the page before the app quits.
    pub async fn stop() -> Result<(), String> {
        blocking(watcher::stop).await.map_err(|error| error.to_string())
    }

    /// Whether this Mac keeps a session.
    pub async fn signed_in() -> Result<bool, String> {
        session::load().map(|session| session.is_some())
    }

    /// Opens my-auth in the browser and keeps the session it leads to.
    pub async fn sign_in() -> Result<SignInResult, String> {
        let sign_in = SignIn::new().map_err(|error| error.to_string())?;
        let callback = next_url_scheme_open_for(DEVICE_SCHEME);
        if !open_url(sign_in.address(SERVER)).await {
            return Err("the browser did not open".into());
        }
        let Some(answer) = sign_in.answer(&callback.await) else { return Ok(SignInResult::Refused) };
        blocking(move || match device::open_session(SERVER, &answer) {
            Ok(session) => {
                session::store(&session)?;
                watcher::signed_in();
                Ok(SignInResult::SignedIn)
            }
            Err(SendError::NotOwner) => Ok(SignInResult::NotOwner),
            Err(SendError::Unreachable) => Ok(SignInResult::Unreachable),
            Err(SendError::SignedOut | SendError::Refused(_)) => Ok(SignInResult::Refused),
            Err(error @ SendError::InsecureAddress) => Err(format!("{error:?}")),
        })
        .await
        .map_err(|error| error.to_string())?
    }

    /// Opens the list of apps and sites that may be shown.
    pub async fn edit_list() -> Result<(), String> {
        rules::edit().map_err(|error| error.to_string())
    }
}
