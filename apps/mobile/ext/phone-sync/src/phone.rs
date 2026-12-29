use std::sync::Once;
use std::thread;

use device::{SendError, Server, SignIn, session};
use health::SyncError;
use nsh_core::prelude::*;
use nsh_platform_ios::{ApplicationEvent, on_application_event};
use objc2::MainThreadMarker;
use protocol::Place;

use crate::{SyncResult, blocking_result, sign_in_sheet};

#[cfg(target_abi = "sim")]
const SERVER: &str = "http://127.0.0.1:8790";
#[cfg(not(target_abi = "sim"))]
const SERVER: &str = "https://status.kawa.ee";

const LOCKED: isize = 6;

pub async fn signed_in() -> Result<bool, String> {
    blocking_result(|| Ok(session::load()?.is_some())).await
}

pub async fn synced_at() -> Result<Option<f64>, String> {
    blocking_result(|| Ok(health::synced_at())).await
}

pub async fn sign_in() -> Result<SyncResult, String> {
    let sign_in = SignIn::new("my-status://signed-in".into())?;
    let Some(callback) = sign_in_sheet::show(sign_in.address(SERVER)).await? else {
        return Ok(SyncResult::SignedOut);
    };
    let result = blocking_result(move || {
        let Some(answer) = sign_in.answer(&callback) else { return Ok(SyncResult::Failed) };
        match device::open_session(SERVER, &answer) {
            Ok(session) => {
                session::store(&session)?;
                health::start_over();
                sync_now()
            }
            Err(error) => Ok(failed(SyncError::Send(error))),
        }
    })
    .await?;
    refresh_place(result).await
}

pub async fn sync() -> Result<SyncResult, String> {
    refresh_place(blocking_result(sync_now).await?).await
}

pub async fn read(path: String) -> Result<String, String> {
    blocking_result(move || server()?.read(&path).map_err(|error| error.to_string())).await
}

pub async fn write(path: String, body: String) -> Result<(), String> {
    blocking_result(move || server()?.write(&path, &body).map_err(|error| error.to_string())).await
}

fn server() -> Result<Server, String> {
    let session = session::load()?.ok_or_else(|| SendError::SignedOut.to_string())?;
    Server::new(SERVER, &session).map_err(|error| error.to_string())
}

async fn refresh_place(result: SyncResult) -> Result<SyncResult, String> {
    if result == SyncResult::Synced {
        run_on_main_thread(|| {
            watch_place();
            place::refresh();
        })
        .await
        .map_err(|error| error.to_string())?;
    }
    Ok(result)
}

pub fn sync_in_background() {
    on_application_event(|event| {
        if let ApplicationEvent::Launched { .. } = event
            && session::load().is_ok_and(|session| session.is_some())
        {
            watch();
            watch_place();
        }
    });
}

fn watch_place() {
    static WATCHING: Once = Once::new();
    let Some(main) = MainThreadMarker::new() else { return };
    WATCHING.call_once(|| {
        place::watch(main, |place| {
            thread::spawn(move || {
                if let Err(error) = send_place(place) {
                    eprintln!("place: {error}");
                }
            });
        });
    });
}

fn send_place(place: Option<Place>) -> Result<(), String> {
    let Some(session) = session::load()? else { return Ok(()) };
    Server::new(SERVER, &session)
        .and_then(|server| server.put_place(place))
        .map_err(|error| error.to_string())
}

fn watch() {
    static WATCHING: Once = Once::new();
    WATCHING.call_once(|| {
        health::watch(|| report("health", upload(health::sync)));
        health::watch_heart_rate(|| {
            if health::heart_rate_due() {
                report("heart rate", upload(health::sync_heart_rate));
            }
        });
    });
}

fn report(name: &str, result: Result<SyncResult, String>) {
    match result {
        Ok(result) => eprintln!("{name}: {result:?}"),
        Err(error) => eprintln!("{name}: {error}"),
    }
}

// The session outlives the app in the Keychain and the permission does not, so every sync asks.
// iOS shows the sheet only while there is something left to decide.
fn sync_now() -> Result<SyncResult, String> {
    if !health::is_available() {
        return Ok(SyncResult::Unavailable);
    }
    if let Err(error) = health::request_access() {
        return Ok(failed(error));
    }
    let result = upload(|server| health::sync(server).and_then(|()| health::sync_heart_rate(server)))?;
    if result == SyncResult::Synced {
        watch();
    }
    Ok(result)
}

fn upload(send: impl FnOnce(&Server) -> Result<(), SyncError>) -> Result<SyncResult, String> {
    let Some(session) = session::load()? else { return Ok(SyncResult::SignedOut) };
    let sent = Server::new(SERVER, &session).map_err(SyncError::Send).and_then(|server| send(&server));
    let result = sent.map_or_else(failed, |()| SyncResult::Synced);
    if result == SyncResult::SignedOut {
        session::delete()?;
    }
    Ok(result)
}

fn failed(error: SyncError) -> SyncResult {
    match error {
        SyncError::Health(LOCKED) => SyncResult::Locked,
        SyncError::NoData => SyncResult::NoData,
        SyncError::Send(SendError::SignedOut) => SyncResult::SignedOut,
        SyncError::Send(SendError::NotOwner) => SyncResult::NotOwner,
        SyncError::Send(SendError::Unreachable) => SyncResult::Unreachable,
        SyncError::Health(_) | SyncError::NoAnswer | SyncError::Send(_) => SyncResult::Failed,
    }
}
