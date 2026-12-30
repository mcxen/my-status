#[cfg(target_os = "ios")]
mod phone;
#[cfg(target_os = "ios")]
mod sign_in_sheet;
#[cfg(not(target_os = "ios"))]
mod phone {
    use crate::SyncResult;

    pub async fn signed_in() -> Result<bool, String> {
        Ok(false)
    }

    pub async fn synced_at() -> Result<Option<f64>, String> {
        Ok(None)
    }

    pub async fn sign_in(_token: String) -> Result<SyncResult, String> {
        Ok(SyncResult::Unavailable)
    }

    pub async fn sync() -> Result<SyncResult, String> {
        Ok(SyncResult::Unavailable)
    }

    pub async fn read(_path: String) -> Result<String, String> {
        Err("Not on a phone".into())
    }

    pub async fn write(_path: String, _body: String) -> Result<(), String> {
        Err("Not on a phone".into())
    }
}

use nsh_core::prelude::*;

#[native_module("phone-sync")]
fn native(registry: &mut Registry) {
    registry.module::<PhoneSync>();
    #[cfg(target_os = "ios")]
    phone::background_sync();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum SyncResult {
    Synced,
    SignedOut,
    NotOwner,
    Locked,
    NoData,
    Unreachable,
    Failed,
    Unavailable,
}

/// Uploads Health readings and the rough place of this phone, and speaks to the status page as its owner.
#[module]
pub struct PhoneSync;

#[module]
impl PhoneSync {
    /// Whether this phone has a session.
    pub async fn signed_in() -> Result<bool, String> {
        phone::signed_in().await
    }

    /// When the last sync ended, in seconds since 1970.
    pub async fn synced_at() -> Result<Option<f64>, String> {
        phone::synced_at().await
    }

    /// Asks the owner to sign in, then uploads the whole history.
    pub async fn sign_in(token: String) -> Result<SyncResult, String> {
        phone::sign_in(token).await
    }

    /// Uploads what changed since the last sync, and where the phone is.
    pub async fn sync() -> Result<SyncResult, String> {
        phone::sync().await
    }

    /// What an API route of the status page answers the owner, as JSON.
    pub async fn read(path: String) -> Result<String, String> {
        phone::read(path).await
    }

    /// Replaces what an API route of the status page holds with `body`, which is JSON.
    pub async fn write(path: String, body: String) -> Result<(), String> {
        phone::write(path, body).await
    }
}

#[cfg(target_os = "ios")]
async fn blocking_result<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    blocking(task).await.map_err(|error| error.to_string())?
}
