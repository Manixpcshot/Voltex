//! Profiles: a named Minecraft setup (game version + loader + the version it
//! launches) with its own mod list. Each profile keeps its mod jars in
//! `<game dir>/profiles/<id>/mods`. When the profile is active, those jars are
//! copied into the folder the game actually runs from. Stored in
//! `<config dir>/profiles.json`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{LauncherError, Result};
use crate::paths;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct InstalledMod {
    /// `modrinth` or `curseforge`.
    pub provider: String,
    /// Project id on that provider (Modrinth project id or CurseForge mod id).
    pub project_id: String,
    pub title: String,
    pub version_name: String,
    pub file_name: String,
    /// `true` when the mod was pulled in as a required dependency.
    pub dependency: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// Minecraft game version, e.g. `1.21.4`.
    pub game_version: String,
    /// `fabric`, `forge` or `vanilla`.
    pub loader: String,
    /// Launcher version id this profile runs, e.g. `voltex-fabric-1.21.4`.
    pub version_id: String,
    pub mods: Vec<InstalledMod>,
    pub created_at: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProfileStore {
    pub profiles: Vec<Profile>,
    pub active_id: Option<String>,
}

fn store_path() -> Result<PathBuf> {
    Ok(paths::config_dir()?.join("profiles.json"))
}

pub fn load() -> ProfileStore {
    store_path()
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(store: &ProfileStore) -> Result<()> {
    let path = store_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(store)?)?;
    Ok(())
}

/// Folder that holds a profile's downloaded mod jars.
pub fn profile_mods_dir(game_dir: &Path, profile_id: &str) -> PathBuf {
    game_dir.join("profiles").join(profile_id).join("mods")
}

/// Folder the game runs from for a launcher version id. Exclusive builds have
/// their own instance folder; everything else runs from the game dir.
pub fn run_dir_for(game_dir: &Path, version_id: &str) -> PathBuf {
    match crate::exclusive::find(version_id) {
        Some(spec) => crate::exclusive::instance_dir(game_dir, &crate::exclusive::spec_id(spec)),
        None => game_dir.to_path_buf(),
    }
}

/// Jar names that any profile for this version may have copied into a run folder.
pub fn known_jars(store: &ProfileStore, version_id: &str) -> HashSet<String> {
    store
        .profiles
        .iter()
        .filter(|p| p.version_id == version_id)
        .flat_map(|p| p.mods.iter().map(|m| m.file_name.clone()))
        .collect()
}

/// Makes `run_dir/mods` hold exactly the jars of `profile` (none when `None`).
/// Jars listed in `known` that the profile does not use are removed, so mods
/// from a previously active profile never stay loaded. The HUD mod and Fabric
/// API are never in `known`, so they are left alone.
pub fn sync_mods(
    game_dir: &Path,
    profile: Option<&Profile>,
    known: &HashSet<String>,
    run_dir: &Path,
) -> Result<usize> {
    let target = run_dir.join("mods");
    std::fs::create_dir_all(&target)?;

    let wanted: HashSet<String> = profile
        .map(|p| p.mods.iter().map(|m| m.file_name.clone()).collect())
        .unwrap_or_default();
    for name in known {
        if !wanted.contains(name) {
            let _ = std::fs::remove_file(target.join(name));
        }
    }

    let mut copied = 0;
    if let Some(profile) = profile {
        let source = profile_mods_dir(game_dir, &profile.id);
        for installed in &profile.mods {
            let from = source.join(&installed.file_name);
            if !from.is_file() {
                continue;
            }
            std::fs::copy(&from, target.join(&installed.file_name))?;
            copied += 1;
        }
    }
    Ok(copied)
}

/// Applies the profile (or none) to the folder the game runs from for `version_id`.
pub fn apply_to_run_dir(
    game_dir: &Path,
    store: &ProfileStore,
    profile: Option<&Profile>,
    version_id: &str,
) -> Result<usize> {
    let known = known_jars(store, version_id);
    sync_mods(game_dir, profile, &known, &run_dir_for(game_dir, version_id))
}

/// Removes a jar from the profile folder and from the launch folder.
pub fn remove_jar(game_dir: &Path, profile: &Profile, file_name: &str) {
    let _ = std::fs::remove_file(profile_mods_dir(game_dir, &profile.id).join(file_name));
    let run_dir = run_dir_for(game_dir, &profile.version_id);
    let _ = std::fs::remove_file(run_dir.join("mods").join(file_name));
}

pub fn new_id(now: u64) -> String {
    format!("p{now:x}")
}

pub fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn find_mut<'a>(store: &'a mut ProfileStore, id: &str) -> Result<&'a mut Profile> {
    store
        .profiles
        .iter_mut()
        .find(|profile| profile.id == id)
        .ok_or_else(|| LauncherError::NotFound(format!("profile {id} does not exist")))
}
