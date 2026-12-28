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

    pub async fn sign_in() -> Result<SyncResult, String> {
        Ok(SyncResult::Unavailable)
    }

    pub async fn sync() -> Result<SyncResult, String> {
        Ok(SyncResult::Unavailable)
    }
}

use nsh_core::prelude::*;

#[cfg(target_abi = "sim")]
const SERVER: &str = "http://127.0.0.1:8790";
#[cfg(not(target_abi = "sim"))]
const SERVER: &str = "https://status.kawa.ee";

#[native_module("phone-sync")]
fn native(registry: &mut Registry) {
    registry.module::<PhoneSync>();
    #[cfg(target_os = "ios")]
    phone::sync_in_background();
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

/// Uploads Health readings and the rough place of this phone.
#[module]
pub struct PhoneSync;

#[module]
impl PhoneSync {
    /// The address readings are sent to.
    pub async fn server() -> String {
        SERVER.into()
    }

    /// Whether this phone has a session.
    pub async fn signed_in() -> Result<bool, String> {
        phone::signed_in().await
    }

    /// Asks the owner to sign in, then uploads the whole history.
    pub async fn sign_in() -> Result<SyncResult, String> {
        phone::sign_in().await
    }

    /// Uploads what changed since the last sync, and where the phone is.
    pub async fn sync() -> Result<SyncResult, String> {
        phone::sync().await
    }
}

#[cfg(target_os = "ios")]
async fn blocking_result<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    blocking(task).await.map_err(|error| error.to_string())?
}
