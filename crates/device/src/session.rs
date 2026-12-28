#[cfg(target_os = "ios")]
use security_framework::access_control::{ProtectionMode, SecAccessControl};
use security_framework::base::Error;
#[cfg(target_os = "macos")]
use security_framework::passwords::set_generic_password;
#[cfg(target_os = "ios")]
use security_framework::passwords::set_generic_password_options;
use security_framework::passwords::{PasswordOptions, delete_generic_password, generic_password};

const SERVICE: &str = "my-status";
const ACCOUNT: &str = "session";
const NOT_FOUND: i32 = -25300;

pub fn load() -> Result<Option<String>, String> {
    match generic_password(PasswordOptions::new_generic_password(SERVICE, ACCOUNT)) {
        Ok(session) => String::from_utf8(session).map(Some).map_err(|error| error.to_string()),
        Err(error) if error.code() == NOT_FOUND => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

pub fn store(session: &str) -> Result<(), String> {
    delete()?;
    replace(session).map_err(|error| error.to_string())
}

pub fn delete() -> Result<(), String> {
    match delete_generic_password(SERVICE, ACCOUNT) {
        Err(error) if error.code() != NOT_FOUND => Err(error.to_string()),
        _ => Ok(()),
    }
}

// Readable while the phone is locked, since uploads run in the background.
#[cfg(target_os = "ios")]
fn replace(session: &str) -> Result<(), Error> {
    let mut options = PasswordOptions::new_generic_password(SERVICE, ACCOUNT);
    options.set_access_control(SecAccessControl::create_with_protection(
        Some(ProtectionMode::AccessibleAfterFirstUnlockThisDeviceOnly),
        0,
    )?);
    set_generic_password_options(session.as_bytes(), options)
}

#[cfg(target_os = "macos")]
fn replace(session: &str) -> Result<(), Error> {
    set_generic_password(SERVICE, ACCOUNT, session.as_bytes())
}
