//! Self-update without signing keys.
//!
//! The launcher asks the public GitHub API for the latest release, compares the
//! tag with its own version and, when a newer Windows installer is published,
//! downloads it from GitHub and runs it silently. A tiny batch script waits for
//! the launcher to exit, runs the installer with `/S` and starts the new version.
//!
//! Trust model: the installer is fetched over HTTPS from the repository's own
//! release assets. There is no extra signature check (that would need a secret
//! key in CI). The `/S` install only runs for builds installed by the NSIS
//! setup (the `uninstall.exe` next to the executable); portable builds get a
//! link to the release page instead.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;

use crate::error::{LauncherError, Result};
use crate::net::fetch_json;
use crate::proc;

const LATEST_API: &str = "https://api.github.com/repos/Manixpcshot/Voltex/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/Manixpcshot/Voltex/releases/latest";
pub const EVENT_UPDATE: &str = "voltex://update";

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    /// True when the latest release is newer than the running build.
    pub available: bool,
    pub release_url: String,
    pub notes: Option<String>,
    /// True when this build can update itself (installed Windows build).
    pub can_self_install: bool,
    pub installer_size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePayload {
    /// `downloading`, `installing`, `error`.
    pub phase: String,
    pub percent: f64,
    pub message: String,
}

/// Parses `v1.2.3`, `1.2` or `1.2.3-beta` into numeric components.
fn parse_version(raw: &str) -> Vec<u64> {
    raw.trim()
        .trim_start_matches(['v', 'V'])
        .split(['.', '-', '+'])
        .map(|part| part.chars().take_while(|c| c.is_ascii_digit()).collect::<String>())
        .take_while(|digits| !digits.is_empty())
        .filter_map(|digits| digits.parse::<u64>().ok())
        .collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let mut a = parse_version(latest);
    let mut b = parse_version(current);
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    a > b
}

fn is_installed_build() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("uninstall.exe")))
        .map(|path| path.exists())
        .unwrap_or(false)
}

fn installer_asset(release: &GhRelease) -> Option<&GhAsset> {
    release
        .assets
        .iter()
        .find(|asset| asset.name.to_ascii_lowercase().ends_with("-setup.exe"))
}

pub async fn check(client: &reqwest::Client) -> Result<UpdateInfo> {
    let release: GhRelease = fetch_json(client, LATEST_API).await?;
    let current = env!("CARGO_PKG_VERSION").to_string();
    let available = is_newer(&release.tag_name, &current);
    let installer = installer_asset(&release);
    let can_self_install = cfg!(windows) && is_installed_build() && installer.is_some();
    Ok(UpdateInfo {
        current_version: current,
        latest_version: release.tag_name.trim_start_matches(['v', 'V']).to_string(),
        available,
        release_url: RELEASES_PAGE.to_string(),
        notes: release.body.clone().filter(|body| !body.trim().is_empty()),
        can_self_install,
        installer_size: installer.map(|asset| asset.size).unwrap_or(0),
    })
}

fn emit(app: &AppHandle, phase: &str, percent: f64, message: impl Into<String>) {
    let _ = app.emit(
        EVENT_UPDATE,
        UpdatePayload {
            phase: phase.to_string(),
            percent,
            message: message.into(),
        },
    );
}

/// Downloads the newest installer, runs it silently and restarts the launcher.
pub async fn install(app: AppHandle, client: &reqwest::Client) -> Result<()> {
    if !cfg!(windows) {
        return Err(LauncherError::Other(
            "automatic updates are only available on Windows".into(),
        ));
    }
    if !is_installed_build() {
        return Err(LauncherError::Other(
            "this is a portable build; download the new version from the release page".into(),
        ));
    }

    let release: GhRelease = fetch_json(client, LATEST_API).await?;
    if !is_newer(&release.tag_name, env!("CARGO_PKG_VERSION")) {
        return Err(LauncherError::Other("the launcher is already up to date".into()));
    }
    let asset = installer_asset(&release)
        .ok_or_else(|| LauncherError::NotFound("no Windows installer in the latest release".into()))?;

    let dir = std::env::temp_dir().join("VoltexUpdate");
    std::fs::create_dir_all(&dir)?;
    let setup = dir.join(&asset.name);
    download_with_progress(&app, client, &asset.browser_download_url, asset.size, &setup).await?;

    emit(&app, "installing", 100.0, "Installing the update");
    let exe = std::env::current_exe()?;
    let script = write_update_script(&dir, &setup, &exe)?;
    proc::command("cmd").arg("/C").arg(&script).spawn()?;

    // Give the script a moment, then close so the installer can replace files.
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(400)).await;
        handle.exit(0);
    });
    Ok(())
}

async fn download_with_progress(
    app: &AppHandle,
    client: &reqwest::Client,
    url: &str,
    expected_size: u64,
    dest: &Path,
) -> Result<()> {
    let mut response = client.get(url).timeout(Duration::from_secs(600)).send().await?;
    let response_status = response.status();
    if !response_status.is_success() {
        return Err(LauncherError::Network(format!("download failed: {response_status}")));
    }
    let total = response.content_length().unwrap_or(expected_size).max(1);
    let mut file = tokio::fs::File::create(dest).await?;
    let mut done: u64 = 0;
    let mut last_percent = -1.0_f64;
    while let Some(chunk) = response.chunk().await? {
        file.write_all(&chunk).await?;
        done += chunk.len() as u64;
        let percent = (done as f64 / total as f64 * 100.0).min(100.0);
        if percent - last_percent >= 1.0 {
            last_percent = percent;
            emit(app, "downloading", percent, "Downloading the update");
        }
    }
    file.flush().await?;
    drop(file);
    if expected_size > 0 && done != expected_size {
        let _ = std::fs::remove_file(dest);
        return Err(LauncherError::Network(format!(
            "download incomplete ({done} of {expected_size} bytes)"
        )));
    }
    Ok(())
}

/// Writes a batch file that waits for the launcher to close, runs the installer
/// silently and starts the updated launcher again.
fn write_update_script(dir: &Path, setup: &Path, exe: &Path) -> Result<PathBuf> {
    let script = dir.join("apply-update.cmd");
    let body = format!(
        "@echo off\r\nping -n 4 127.0.0.1 >nul\r\n\"{}\" /S\r\nstart \"\" \"{}\"\r\n",
        setup.display(),
        exe.display()
    );
    let mut file = std::fs::File::create(&script)?;
    file.write_all(body.as_bytes())?;
    Ok(script)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_numerically() {
        assert!(is_newer("v0.2.0", "0.1.1"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("0.1.1", "0.1.1"));
        assert!(!is_newer("0.1.0", "0.1.1"));
        assert!(is_newer("1.0", "0.9.9"));
    }
}
