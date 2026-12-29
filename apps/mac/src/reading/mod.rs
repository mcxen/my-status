mod away;
mod browser;
mod front_app;
mod load;
mod qq_music;

use std::process::Command;

use device::Observation;
use sysinfo::{Disks, Error, System};

/// The use of the CPU is counted between two readings, so it has to be kept.
pub struct Mac {
    system: System,
    disks: Disks,
}

impl Mac {
    pub fn new() -> Result<Self, Error> {
        Ok(Self { system: System::new()?, disks: Disks::new_with_refreshed_list()? })
    }

    pub fn observe(&mut self) -> Option<Observation> {
        let load = self.load();
        let app = front_app::read()?;
        (!away::is_away()).then(|| Observation { app: Some(app), track: qq_music::track(), load })
    }
}

fn run_script(script: &str) -> Option<String> {
    let output = Command::new("/usr/bin/osascript").args(["-e", script]).output().ok()?;
    String::from_utf8(output.stdout).ok()
}
