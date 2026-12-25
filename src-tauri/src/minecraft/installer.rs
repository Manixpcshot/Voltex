//! Installs a Minecraft version: client jar, libraries, natives and assets.
//!
//! The whole flow is driven from Rust. The web view only receives progress
//! events, so a slow disk or a slow network can never block the UI.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use serde::Serialize;
use tauri::AppHandle;

use crate::error::{IoContext, LauncherError, Result};
use crate::events::{log, Progress};
use crate::minecraft::assets::{object_relative_path, object_url, AssetIndex};
use crate::minecraft::manifest::{self, VersionManifest, VersionSummary, MAVEN_BASE};
use crate::minecraft::version::{
    maven_path_from_name, rules_allow, RuleContext, VersionJson,
};
use crate::net::{download_batch, fetch_bytes, sha1_hex, DownloadJob};

/// Stages of a vanilla install. A loader (Fabric / Forge) adds one more.
pub const BASE_STAGES: u32 = 6;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallReport {
    pub version_id: String,
    pub game_dir: String,
    pub downloaded_files: u32,
    pub skipped_files: u32,
    pub bytes_downloaded: u64,
    pub elapsed_ms: u64,
    pub java_major: u32,
    pub asset_count: u32,
}

pub struct InstallRequest<'a> {
    pub client: &'a reqwest::Client,
    pub app: &'a AppHandle,
    pub game_dir: PathBuf,
    pub version_id: String,
    pub concurrency: usize,
    pub cancel: &'a AtomicBool,
    /// True when a loader is installed right after this, on the same progress
    /// bar. The run then reserves one more stage and does not report "finished".
    pub loader_stage: bool,
}

pub async fn fetch_manifest(client: &reqwest::Client) -> Result<VersionManifest> {
    let cache = crate::paths::config_dir().ok().map(|dir| dir.join("manifest_cache.json"));
    Ok(manifest::load(client, cache.as_deref()).await?.manifest)
}

pub fn version_json_path(game_dir: &Path, version_id: &str) -> PathBuf {
    game_dir
        .join("versions")
        .join(version_id)
        .join(format!("{version_id}.json"))
}

/// Reads a version json from disk if it is cached, otherwise downloads it.
pub async fn load_version_json(
    client: &reqwest::Client,
    game_dir: &Path,
    version_id: &str,
) -> Result<VersionJson> {
    let path = version_json_path(game_dir, version_id);
    if let Ok(bytes) = std::fs::read(&path) {
        if let Ok(parsed) = serde_json::from_slice::<VersionJson>(&bytes) {
            return Ok(parsed);
        }
    }

    let manifest = fetch_manifest(client).await?;
    let summary = manifest
        .find(version_id)
        .ok_or_else(|| LauncherError::NotFound(format!("unknown version {version_id}")))?
        .clone();
    let bytes = fetch_bytes(client, &summary.url).await?;
    if let Some(expected) = &summary.sha1 {
        let actual = sha1_hex(&bytes);
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(LauncherError::Checksum {
                path: summary.url.clone(),
                expected: expected.clone(),
                actual,
            });
        }
    }
    write_bytes(&path, &bytes)?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|err| LauncherError::Other(format!("could not create {parent:?}: {err}")))?;
    }
    std::fs::write(path, bytes)
        .map_err(|err| LauncherError::Other(format!("could not write {path:?}: {err}")))?;
    Ok(())
}

pub async fn install(request: InstallRequest<'_>) -> Result<InstallReport> {
    let InstallRequest {
        client,
        app,
        game_dir,
        version_id,
        concurrency,
        cancel,
        loader_stage,
    } = request;
    // A loader run adds the loader stage and the Voltex mod stage.
    let stage_total = BASE_STAGES + if loader_stage { 2 } else { 0 };

    let started = Instant::now();
    let progress = Progress::new(app.clone());
    let mut downloaded_files = 0u32;
    let mut skipped_files = 0u32;

    check_cancelled(cancel)?;

    // ---------------------------------------------------------------- manifest
    progress.begin_stage("manifest", 0, stage_total, 1, "version_manifest_v2.json");
    log(app, "info", "Fetching the official version manifest from Mojang");
    let manifest = fetch_manifest(client).await?;
    let summary: VersionSummary = manifest
        .find(&version_id)
        .ok_or_else(|| LauncherError::NotFound(format!("unknown version {version_id}")))?
        .clone();
    progress.advance(1, 0, &summary.id);

    // ------------------------------------------------------------ version json
    progress.begin_stage("version", 1, stage_total, 1, &format!("{version_id}.json"));
    let version_bytes = fetch_bytes(client, &summary.url).await?;
    if let Some(expected) = &summary.sha1 {
        let actual = sha1_hex(&version_bytes);
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(LauncherError::Checksum {
                path: format!("{version_id}.json"),
                expected: expected.clone(),
                actual,
            });
        }
    }
    let version: VersionJson = serde_json::from_slice(&version_bytes)?;
    write_bytes(&version_json_path(&game_dir, &version_id), &version_bytes)?;
    progress.advance(1, version_bytes.len() as u64, &format!("{version_id}.json"));

    // ------------------------------------------------------------ client jar
    check_cancelled(cancel)?;
    progress.begin_stage("client", 2, stage_total, 1, &format!("{version_id}.jar"));
    let client_artifact = version
        .downloads
        .as_ref()
        .and_then(|downloads| downloads.client.as_ref())
        .ok_or_else(|| {
            LauncherError::NotFound(format!("{version_id} does not publish a client jar"))
        })?;
    let client_dest = game_dir
        .join("versions")
        .join(&version_id)
        .join(format!("{version_id}.jar"));
    let client_job = DownloadJob::new(client_artifact.url.clone(), client_dest)
        .with_sha1(client_artifact.sha1.clone())
        .with_size(client_artifact.size);
    let (done, skipped) = download_batch(client, vec![client_job], 1, Some(&progress), cancel).await?;
    downloaded_files += done as u32;
    skipped_files += skipped as u32;

    // ------------------------------------------------- libraries and natives
    check_cancelled(cancel)?;
    let context = RuleContext::current();
    let (library_jobs, native_jars) = collect_libraries(&version, &game_dir, &context);
    progress.begin_stage(
        "libraries",
        3,
        stage_total,
        library_jobs.len() as u64,
        format!("{} libraries", library_jobs.len()).as_str(),
    );
    log(
        app,
        "info",
        format!("Downloading {} libraries", library_jobs.len()),
    );
    let (done, skipped) =
        download_batch(client, library_jobs, concurrency, Some(&progress), cancel).await?;
    downloaded_files += done as u32;
    skipped_files += skipped as u32;

    if !native_jars.is_empty() {
        check_cancelled(cancel)?;
        progress.set_label("extracting natives");
        let natives_dir = game_dir.join("natives").join(&version_id);
        let jars = native_jars;
        let target = natives_dir.clone();
        tokio::task::spawn_blocking(move || extract_natives(&jars, &target))
            .await
            .map_err(|err| LauncherError::Other(format!("native extraction failed: {err}")))??;
        log(app, "info", format!("Extracted natives into {}", natives_dir.display()));
    }

    // ------------------------------------------------------------ asset index
    check_cancelled(cancel)?;
    let asset_index_ref = version.asset_index.clone().ok_or_else(|| {
        LauncherError::NotFound(format!("{version_id} has no asset index"))
    })?;
    progress.begin_stage(
        "asset_index",
        4,
        stage_total,
        1,
        &format!("{}.json", asset_index_ref.id),
    );
    let index_dest = game_dir
        .join("assets")
        .join("indexes")
        .join(format!("{}.json", asset_index_ref.id));
    let index_job = DownloadJob::new(asset_index_ref.url.clone(), index_dest.clone())
        .with_sha1(asset_index_ref.sha1.clone())
        .with_size(asset_index_ref.size);
    let (done, skipped) =
        download_batch(client, vec![index_job], 1, Some(&progress), cancel).await?;
    downloaded_files += done as u32;
    skipped_files += skipped as u32;

    // ---------------------------------------------------------------- objects
    let index_bytes = std::fs::read(&index_dest)?;
    let asset_index: AssetIndex = serde_json::from_slice(&index_bytes)?;
    let objects = asset_index.unique_objects();
    let total_assets = objects.len() as u64;
    progress.begin_stage(
        "assets",
        5,
        stage_total,
        total_assets,
        format!("{total_assets} assets").as_str(),
    );
    log(
        app,
        "info",
        format!(
            "Downloading {} assets ({:.1} MB)",
            total_assets,
            asset_index.total_size() as f64 / 1_048_576.0
        ),
    );

    let asset_jobs: Vec<DownloadJob> = objects
        .iter()
        .map(|object| {
            DownloadJob::new(
                object_url(&object.hash),
                game_dir.join(object_relative_path(&object.hash)),
            )
            .with_sha1(Some(object.hash.clone()))
            .with_size(Some(object.size))
        })
        .collect();
    let (done, skipped) =
        download_batch(client, asset_jobs, concurrency, Some(&progress), cancel).await?;
    downloaded_files += done as u32;
    skipped_files += skipped as u32;

    if !loader_stage {
        progress.finish();
    }

    let report = InstallReport {
        version_id: version_id.clone(),
        game_dir: game_dir.to_string_lossy().to_string(),
        downloaded_files,
        skipped_files,
        bytes_downloaded: progress.bytes_done(),
        elapsed_ms: started.elapsed().as_millis() as u64,
        java_major: version.required_java_major(),
        asset_count: total_assets as u32,
    };

    write_marker(&game_dir, &report)?;
    log(
        app,
        "success",
        format!(
            "{} is ready ({} files downloaded, {} already up to date)",
            version_id, report.downloaded_files, report.skipped_files
        ),
    );
    Ok(report)
}

fn check_cancelled(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::SeqCst) {
        return Err(LauncherError::Cancelled);
    }
    Ok(())
}

/// Builds the download list for libraries and collects the native jars that
/// have to be extracted afterwards.
fn collect_libraries(
    version: &VersionJson,
    game_dir: &Path,
    context: &RuleContext,
) -> (Vec<DownloadJob>, Vec<(PathBuf, Vec<String>)>) {
    let libraries_dir = game_dir.join("libraries");
    let mut jobs: Vec<DownloadJob> = Vec::new();
    let mut natives: Vec<(PathBuf, Vec<String>)> = Vec::new();

    for library in &version.libraries {
        if !rules_allow(&library.rules, context) {
            continue;
        }

        if let Some(artifact) = library.artifact() {
            let relative = library.maven_path();
            jobs.push(
                DownloadJob::new(artifact.url.clone(), libraries_dir.join(&relative))
                    .with_sha1(artifact.sha1.clone())
                    .with_size(artifact.size),
            );
        }

        if let Some(classifier) = library.native_classifier(context) {
            let exclude = library
                .extract
                .as_ref()
                .filter(|extract| !extract.exclude.is_empty())
                .map(|extract| extract.exclude.clone())
                .unwrap_or_else(|| vec!["META-INF/".to_string()]);

            if let Some(artifact) = library.classifier(&classifier) {
                let relative = artifact
                    .path
                    .clone()
                    .unwrap_or_else(|| maven_path_from_name(&format!("{}:{}", library.name, classifier)));
                let dest = libraries_dir.join(&relative);
                jobs.push(
                    DownloadJob::new(artifact.url.clone(), dest.clone())
                        .with_sha1(artifact.sha1.clone())
                        .with_size(artifact.size),
                );
                natives.push((dest, exclude));
            } else {
                // Pre-1.12 libraries list natives without a downloads block.
                let coordinate = format!("{}:{}", library.name, classifier);
                let relative = maven_path_from_name(&coordinate);
                let dest = libraries_dir.join(&relative);
                jobs.push(DownloadJob::new(
                    format!("{MAVEN_BASE}/{}", relative),
                    dest.clone(),
                ));
                natives.push((dest, exclude));
            }
        }
    }

    (jobs, natives)
}

fn extract_natives(jars: &[(PathBuf, Vec<String>)], dest: &Path) -> Result<()> {
    std::fs::create_dir_all(dest)
        .map_err(|err| LauncherError::Other(format!("could not create {dest:?}: {err}")))?;

    for (jar, exclude) in jars {
        if !jar.exists() {
            continue;
        }
        let file = std::fs::File::open(jar).context(format!("could not open {}", jar.display()))?;
        let mut archive = zip::ZipArchive::new(file)?;
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index)?;
            let entry_name = match entry.enclosed_name() {
                Some(path) => path.to_string_lossy().replace('\\', "/"),
                None => continue,
            };
            if entry_name.ends_with('/') {
                continue;
            }
            if exclude
                .iter()
                .any(|pattern| entry_name.starts_with(pattern.as_str()))
            {
                continue;
            }
            if !is_native_library(&entry_name) {
                continue;
            }
            let file_name = match entry_name.rsplit('/').next() {
                Some(name) if !name.is_empty() => name.to_string(),
                _ => continue,
            };
            let out_path = dest.join(file_name);
            let mut out = std::fs::File::create(&out_path)
                .map_err(|err| LauncherError::Other(format!("could not create {out_path:?}: {err}")))?;
            std::io::copy(&mut entry, &mut out)
                .map_err(|err| LauncherError::Other(format!("could not write {out_path:?}: {err}")))?;
        }
    }
    Ok(())
}

fn is_native_library(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [".dll", ".so", ".dylib", ".jnilib"]
        .iter()
        .any(|extension| lower.ends_with(extension))
}

pub fn write_marker(game_dir: &Path, report: &InstallReport) -> Result<()> {
    let marker = serde_json::json!({
        "launcher": "voltex",
        "versionId": report.version_id,
        "installedAt": std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default(),
        "files": report.downloaded_files + report.skipped_files,
        "javaMajor": report.java_major,
    });
    let path = game_dir
        .join("versions")
        .join(&report.version_id)
        .join("voltex-install.json");
    write_bytes(&path, serde_json::to_string_pretty(&marker)?.as_bytes())
}

/// Installed version folders that contain both a json document and a jar.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledVersion {
    pub id: String,
    pub path: String,
    pub has_client: bool,
    pub installed_at: Option<u64>,
}

pub fn list_installed(game_dir: &Path) -> Vec<InstalledVersion> {
    let versions_dir = game_dir.join("versions");
    let mut installed = Vec::new();
    let Ok(entries) = std::fs::read_dir(&versions_dir) else {
        return installed;
    };
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let id = entry.file_name().to_string_lossy().to_string();
        let has_json = entry.path().join(format!("{id}.json")).exists();
        let has_client = entry.path().join(format!("{id}.jar")).exists();
        if !has_json {
            continue;
        }
        installed.push(InstalledVersion {
            id,
            path: entry.path().to_string_lossy().to_string(),
            has_client,
            installed_at: read_installed_at(&entry.path().join("voltex-install.json")),
        });
    }
    installed.sort_by(|a, b| a.id.cmp(&b.id));
    installed
}

fn read_installed_at(marker: &Path) -> Option<u64> {
    let raw = std::fs::read_to_string(marker).ok()?;
    let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
    value.get("installedAt")?.as_u64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_extensions() {
        assert!(is_native_library("lwjgl.dll"));
        assert!(is_native_library("META-INF/lib/liblwjgl.so"));
        assert!(!is_native_library("META-INF/MANIFEST.MF"));
    }
}
