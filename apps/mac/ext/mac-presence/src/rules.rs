use std::path::PathBuf;
use std::process::Command;
use std::{env, fs, io};

use device::Rules;

const DEFAULT: &str = include_str!("../rules.json");

// The list says what the owner uses, so it stays on this Mac.
fn file() -> io::Result<PathBuf> {
    let home = env::home_dir().ok_or(io::ErrorKind::NotFound)?;
    let file = home.join("Library/Application Support/my-status/rules.json");
    if !file.exists() {
        fs::create_dir_all(file.with_file_name(""))?;
        fs::write(&file, DEFAULT)?;
    }
    Ok(file)
}

pub fn load() -> io::Result<Rules> {
    Ok(serde_json::from_str(&fs::read_to_string(file()?)?)?)
}

pub fn edit() -> io::Result<()> {
    Command::new("/usr/bin/open").arg("-t").arg(file()?).status().map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_list() {
        let rules: Rules = serde_json::from_str(DEFAULT).unwrap();
        assert!(rules.apps.contains_key("com.mitchellh.ghostty"));
        assert!(!rules.apps.contains_key("com.tencent.xinWeChat"));
    }
}
