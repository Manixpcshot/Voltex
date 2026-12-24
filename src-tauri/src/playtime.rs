//! Play-time statistics per Minecraft version, stored in `playtime.json`
//! next to the launcher settings.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::paths;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct VersionPlaytime {
    pub total_seconds: u64,
    pub sessions: u32,
    /// Unix seconds of the last session end.
    pub last_played: u64,
}

pub type PlaytimeMap = HashMap<String, VersionPlaytime>;

fn store_path() -> Result<PathBuf> {
    Ok(paths::config_dir()?.join("playtime.json"))
}

pub fn load() -> PlaytimeMap {
    store_path()
        .ok()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Adds one finished session to the totals of `version_id`.
pub fn record(version_id: &str, seconds: u64, now: u64) -> Result<()> {
    let mut map = load();
    let entry = map.entry(version_id.to_string()).or_default();
    entry.total_seconds += seconds;
    entry.sessions += 1;
    entry.last_played = now;
    let path = store_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, serde_json::to_vec_pretty(&map)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playtime_entry_defaults_to_zero() {
        let entry = VersionPlaytime::default();
        assert_eq!(entry.total_seconds, 0);
        assert_eq!(entry.sessions, 0);
    }
}
