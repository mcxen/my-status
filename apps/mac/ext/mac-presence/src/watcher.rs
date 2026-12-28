use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime};

use device::{Publisher, SendError, Server, session};
use mac::Mac;
use protocol::ClearReason;

use crate::{PresenceStatus, SERVER, rules};

const INTERVAL: Duration = Duration::from_secs(5);

enum Command {
    Pause(bool),
    SignedIn,
    Stop(Sender<()>),
}

static COMMANDS: OnceLock<Sender<Command>> = OnceLock::new();
static STATUS: Mutex<PresenceStatus> = Mutex::new(PresenceStatus::SignedOut);

pub fn start(paused: bool) -> Result<(), String> {
    if COMMANDS.get().is_some() {
        set_paused(paused);
        return Ok(());
    }
    let mac = Mac::new().map_err(|error| error.to_string())?;
    let (sender, commands) = channel();
    if COMMANDS.set(sender).is_ok() {
        thread::spawn(move || Watcher { publisher: None, mac, paused }.run(&commands));
    }
    Ok(())
}

pub fn status() -> PresenceStatus {
    *STATUS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn set_paused(paused: bool) {
    send(Command::Pause(paused));
}

pub fn signed_in() {
    send(Command::SignedIn);
}

pub fn stop() {
    let (done, stopped) = channel();
    send(Command::Stop(done));
    // An error means that nothing was running.
    stopped.recv().ok();
}

fn send(command: Command) {
    if let Some(commands) = COMMANDS.get() {
        commands.send(command).ok();
    }
}

struct Watcher {
    publisher: Option<Publisher<Server>>,
    mac: Mac,
    paused: bool,
}

impl Watcher {
    fn run(mut self, commands: &Receiver<Command>) {
        loop {
            let status = self.publish().unwrap_or_else(|error| {
                eprintln!("presence: {error}");
                PresenceStatus::Failed
            });
            *STATUS.lock().unwrap_or_else(PoisonError::into_inner) = status;
            match commands.recv_timeout(INTERVAL) {
                Ok(Command::Pause(paused)) => self.paused = paused,
                Ok(Command::SignedIn) => self.publisher = None,
                Ok(Command::Stop(done)) => {
                    if let Some(publisher) = &mut self.publisher
                        && let Err(error) = publisher.clear(ClearReason::Shutdown, now())
                    {
                        eprintln!("presence: {error:?}");
                    }
                    done.send(()).ok();
                    return;
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn publish(&mut self) -> Result<PresenceStatus, String> {
        let publisher = match &mut self.publisher {
            Some(publisher) => publisher,
            None => {
                let Some(session) = session::load()? else { return Ok(PresenceStatus::SignedOut) };
                let server = Server::new(SERVER, &session).map_err(|error| format!("{error:?}"))?;
                self.publisher.insert(Publisher::new(server))
            }
        };
        let (sent, status) = if self.paused {
            (publisher.clear(ClearReason::Paused, now()), PresenceStatus::Paused)
        } else if let Ok(rules) = rules::load() {
            match self.mac.observe() {
                Some(observation) => {
                    let shared = rules.shows(&observation);
                    let status = if shared { PresenceStatus::Shared } else { PresenceStatus::NotListed };
                    (publisher.publish(&rules, observation, now()), status)
                }
                None => (publisher.clear(ClearReason::Sleep, now()), PresenceStatus::Away),
            }
        } else {
            (publisher.clear(ClearReason::PrivacyChanged, now()), PresenceStatus::BadList)
        };
        match sent {
            Ok(()) => Ok(status),
            Err(SendError::SignedOut) => {
                self.publisher = None;
                session::delete()?;
                Ok(PresenceStatus::SignedOut)
            }
            Err(SendError::NotOwner) => Ok(PresenceStatus::NotOwner),
            Err(SendError::Unreachable) => Ok(PresenceStatus::Unreachable),
            Err(error) => Err(format!("{error:?}")),
        }
    }
}

fn now() -> Duration {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default()
}
