use serde::{Deserialize, Serialize};

use crate::{Refused, presence::text};

const TEXT: usize = 60;

/// What the owner says they are doing, in their own words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields)]
pub struct Notice {
    pub text: String,
    /// Unix milliseconds. `None` shows it until it is taken down.
    pub until: Option<i64>,
}

impl Notice {
    pub fn check(&self) -> Result<(), Refused> {
        text(&self.text, TEXT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts() {
        let check = |text: &str| Notice { text: text.into(), until: None }.check();
        assert_eq!(check("在图书馆"), Ok(()));
        assert_eq!(check(&"学".repeat(60)), Ok(()));
        for refused in ["", " Out", "Out\n", &"a".repeat(61)] {
            assert!(check(refused).is_err(), "{refused:?}");
        }
    }
}
