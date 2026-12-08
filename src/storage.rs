//! Small JSON persistence layer (`~/.config/monkeytype-rs/`).

use std::path::PathBuf;

fn dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    let mut d = base.unwrap_or_else(|| PathBuf::from("."));
    d.push("monkeytype-rs");
    d
}

pub fn load<T: serde::de::DeserializeOwned>(name: &str) -> Option<T> {
    let path = dir().join(name);
    let data = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

pub fn save<T: serde::Serialize>(name: &str, value: &T) {
    let d = dir();
    if std::fs::create_dir_all(&d).is_err() {
        return;
    }
    if let Ok(json) = serde_json::to_string_pretty(value) {
        let _ = std::fs::write(d.join(name), json);
    }
}

pub fn clear(name: &str) {
    let _ = std::fs::remove_file(dir().join(name));
}
