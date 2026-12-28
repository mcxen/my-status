use serde::{Deserialize, Serialize};

pub const DEVICE_SCHEME: &str = "my-status";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceSignIn {
    pub code: String,
    pub verifier: String,
}
