use std::process::Command;

use url::Url;

const CHROME: &str = "com.google.Chrome";
const ACTIVE_TAB: &str = r#"
with timeout of 2 seconds
    tell application id "com.google.Chrome"
        if mode of front window is "normal" then return URL of active tab of front window
    end tell
end timeout
return """#;

// Only Chrome: Safari does not tell scripts whether a window is private.
pub fn host(bundle_id: &str) -> Option<String> {
    if bundle_id != CHROME {
        return None;
    }
    let output = Command::new("/usr/bin/osascript").args(["-e", ACTIVE_TAB]).output().ok()?;
    parse_host(&String::from_utf8(output.stdout).ok()?)
}

fn parse_host(address: &str) -> Option<String> {
    Url::parse(address.trim()).ok()?.host_str().map(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts() {
        let host = |address| parse_host(address);
        assert_eq!(host("https://user:pw@GitHub.com:443/a?token=1#b\n").as_deref(), Some("github.com"));
        assert_eq!(host("chrome://settings/passwords").as_deref(), Some("settings"));
        assert_eq!(host("file:///Users/me/secret.pdf"), None);
        assert_eq!(host("\n"), None);
    }
}
