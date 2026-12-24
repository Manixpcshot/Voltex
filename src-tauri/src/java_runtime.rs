//! Managed Java runtimes: finds the JRE for a Minecraft version, and if none is
//! installed downloads one from Adoptium (Eclipse Temurin) and checks its SHA-256.
//!
//! Runtimes live in `<data dir>/Voltex/runtimes/java-<major>/`.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use sha2::{Digest, Sha256};
use tauri::AppHandle;

use crate::error::{LauncherError, Result};
use crate::events::log;
use crate::net::{fetch_bytes, fetch_json};
use crate::paths;

#[derive(Debug, Deserialize)]
struct AdoptiumRelease {
    binary: AdoptiumBinary,
}

#[derive(Debug, Deserialize)]
struct AdoptiumBinary {
    package: AdoptiumPackage,
}

#[derive(Debug, Deserialize)]
struct AdoptiumPackage {
    link: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    checksum: Option<String>,
    name: String,
}

fn java_exe_name() -> &'static str {
    if cfg!(windows) {
        "java.exe"
    } else {
        "java"
    }
}

pub fn runtimes_dir() -> Result<PathBuf> {
    Ok(paths::data_dir()?.join("runtimes"))
}

fn runtime_root(major: u32) -> Result<PathBuf> {
    Ok(runtimes_dir()?.join(format!("java-{major}")))
}

/// Looks for `bin/java(.exe)` anywhere under `dir`.
fn find_java_exe(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("bin") {
                let candidate = path.join(java_exe_name());
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            subdirs.push(path);
        }
    }
    subdirs.iter().find_map(|sub| find_java_exe(sub))
}

/// A runtime this launcher downloaded earlier for `major`, if it still exists.
pub fn find_managed(major: u32) -> Option<PathBuf> {
    let root = runtime_root(major).ok()?;
    if !root.is_dir() {
        return None;
    }
    find_java_exe(&root)
}

fn adoptium_os() -> Result<&'static str> {
    match std::env::consts::OS {
        "windows" => Ok("windows"),
        "linux" => Ok("linux"),
        "macos" => Ok("mac"),
        other => Err(LauncherError::Other(format!("no Java builds for {other}"))),
    }
}

fn adoptium_arch() -> Result<&'static str> {
    match std::env::consts::ARCH {
        "x86_64" => Ok("x64"),
        "aarch64" => Ok("aarch64"),
        other => Err(LauncherError::Other(format!("no Java builds for {other}"))),
    }
}

/// Downloads and unpacks a Temurin JRE for `major`, returns its java executable.
pub async fn download(app: &AppHandle, client: &reqwest::Client, major: u32) -> Result<PathBuf> {
    if !cfg!(windows) {
        return Err(LauncherError::Other(format!(
            "automatic Java {major} download is only available on Windows; install Java {major} manually"
        )));
    }
    let url = format!(
        "https://api.adoptium.net/v3/assets/latest/{major}/hotspot?architecture={}&image_type=jre&os={}&vendor=eclipse",
        adoptium_arch()?,
        adoptium_os()?
    );
    let releases: Vec<AdoptiumRelease> = fetch_json(client, &url).await?;
    let package = releases
        .into_iter()
        .next()
        .map(|release| release.binary.package)
        .ok_or_else(|| LauncherError::NotFound(format!("no Java {major} runtime available")))?;

    log(app, "info", format!("Downloading {} ({} MB)", package.name, package.size / 1_048_576));
    let bytes = fetch_bytes(client, &package.link).await?;

    if let Some(expected) = &package.checksum {
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let actual = hex::encode(hasher.finalize());
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(LauncherError::Checksum {
                path: package.name.clone(),
                expected: expected.clone(),
                actual,
            });
        }
    }

    let root = runtime_root(major)?;
    let staging = runtimes_dir()?.join(format!("java-{major}.partial"));
    let target = root.clone();
    let staging_for_task = staging.clone();
    tokio::task::spawn_blocking(move || -> Result<()> {
        let _ = fs::remove_dir_all(&staging_for_task);
        fs::create_dir_all(&staging_for_task)?;
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
        for index in 0..archive.len() {
            let mut file = archive.by_index(index)?;
            let Some(relative) = file.enclosed_name() else { continue };
            let out_path = staging_for_task.join(relative);
            if file.is_dir() {
                fs::create_dir_all(&out_path)?;
                continue;
            }
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out = fs::File::create(&out_path)?;
            std::io::copy(&mut file, &mut out)?;
        }
        let _ = fs::remove_dir_all(&target);
        fs::rename(&staging_for_task, &target)?;
        Ok(())
    })
    .await
    .map_err(|err| LauncherError::Other(format!("Java unpack failed: {err}")))??;

    find_managed(major).ok_or_else(|| {
        LauncherError::NotFound(format!("java executable not found in the Java {major} download"))
    })
}
