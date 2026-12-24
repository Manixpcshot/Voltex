//! The official Mojang version manifest (`version_manifest_v2.json`).

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{LauncherError, Result};

pub const VERSION_MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
/// Community mirror of the same manifest (same schema). Used when the official
/// host cannot be reached, e.g. on networks that block Mojang's servers.
pub const MIRROR_MANIFEST_URL: &str = "https://bmclapi2.bangbang93.com/mc/game/version_manifest_v2.json";
const PROBE_TIMEOUT: Duration = Duration::from_secs(12);
pub const ASSET_OBJECT_BASE: &str = "https://resources.download.minecraft.net";
pub const MAVEN_BASE: &str = "https://libraries.minecraft.net";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VersionManifest {
    pub latest: LatestVersions,
    pub versions: Vec<VersionSummary>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LatestVersions {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VersionSummary {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    #[serde(default)]
    pub time: String,
    #[serde(rename = "releaseTime", default)]
    pub release_time: String,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(rename = "complianceLevel", default)]
    pub compliance_level: Option<u32>,
}

impl VersionSummary {
    pub fn is_release(&self) -> bool {
        self.kind == "release"
    }

    /// `old_beta` / `old_alpha` versions are listed but not installable by
    /// phase 1 of the launcher.
    pub fn is_legacy(&self) -> bool {
        self.kind.starts_with("old_")
    }
}

impl VersionManifest {
    pub fn find(&self, id: &str) -> Option<&VersionSummary> {
        self.versions.iter().find(|version| version.id == id)
    }
}

/// A manifest plus where it came from, so the UI can tell the user whether the
/// list is live, served by the mirror, or restored from the offline cache.
#[derive(Debug, Clone, Serialize)]
pub struct ManifestSnapshot {
    pub manifest: VersionManifest,
    /// `official`, `mirror` or `cache`.
    pub source: String,
    /// Unix seconds when the manifest was downloaded (or cached).
    pub fetched_at: u64,
    /// Human readable explanation when the list did not come from the official host.
    pub notice: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct CacheFile {
    saved_at: u64,
    manifest: VersionManifest,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

async fn fetch_single(client: &reqwest::Client, url: &str) -> Result<VersionManifest> {
    let response = client.get(url).timeout(PROBE_TIMEOUT).send().await?;
    let response = response.error_for_status()?;
    let bytes = response.bytes().await?;
    let manifest: VersionManifest = serde_json::from_slice(&bytes)?;
    if manifest.versions.is_empty() {
        return Err(LauncherError::Network("manifest is empty".into()));
    }
    Ok(manifest)
}

fn read_cache(path: Option<&Path>) -> Option<CacheFile> {
    let bytes = std::fs::read(path?).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn write_cache(path: Option<&Path>, manifest: &VersionManifest, saved_at: u64) {
    let Some(path) = path else { return };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let file = CacheFile { saved_at, manifest: manifest.clone() };
    if let Ok(bytes) = serde_json::to_vec(&file) {
        let _ = std::fs::write(path, bytes);
    }
}

/// Loads the version manifest through a cascade of sources:
/// official Mojang host -> community mirror -> last successful copy on disk.
pub async fn load(client: &reqwest::Client, cache_file: Option<&Path>) -> Result<ManifestSnapshot> {
    let mut reasons: Vec<String> = Vec::new();

    match fetch_single(client, VERSION_MANIFEST_URL).await {
        Ok(manifest) => {
            let now = now_secs();
            write_cache(cache_file, &manifest, now);
            return Ok(ManifestSnapshot { manifest, source: "official".into(), fetched_at: now, notice: None });
        }
        Err(err) => reasons.push(format!("official host: {err}")),
    }

    match fetch_single(client, MIRROR_MANIFEST_URL).await {
        Ok(manifest) => {
            let now = now_secs();
            write_cache(cache_file, &manifest, now);
            return Ok(ManifestSnapshot {
                manifest,
                source: "mirror".into(),
                fetched_at: now,
                notice: Some("The official Mojang host is unreachable, so the list comes from a mirror.".into()),
            });
        }
        Err(err) => reasons.push(format!("mirror: {err}")),
    }

    if let Some(cached) = read_cache(cache_file) {
        return Ok(ManifestSnapshot {
            manifest: cached.manifest,
            source: "cache".into(),
            fetched_at: cached.saved_at,
            notice: Some("You are offline. Showing the last list that was downloaded successfully.".into()),
        });
    }

    Err(LauncherError::Network(format!(
        "could not load the version list ({})",
        reasons.join("; ")
    )))
}
