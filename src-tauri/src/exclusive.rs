//! Curated "Exclusive" builds: a vanilla base, a mod loader, Fabric API and
//! the Voltex HUD mod.
//!
//! The HUD jar is published with every launcher release, so each launcher
//! fetches the jar that matches its own version. The mod is refreshed when the
//! launcher updates and before every launch. Each build runs from its own
//! folder (`instances/<id>`), so its mods never reach vanilla versions.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};
use tauri::AppHandle;

use crate::error::{LauncherError, Result};
use crate::events::{log, Progress};
use crate::minecraft::installer::{self, InstallReport, InstallRequest};
use crate::minecraft::launch;
use crate::minecraft::version::maven_path_from_name;
use crate::net::{download_batch, download_file, fetch_bytes, fetch_json, sha1_hex, DownloadJob};

const FABRIC_META: &str = "https://meta.fabricmc.net/v2/versions/loader";
const FABRIC_MAVEN: &str = "https://maven.fabricmc.net/";
const RELEASE_BASE: &str = "https://github.com/Manixpcshot/Voltex/releases/download";
/// File name of the HUD jar inside an instance's mods folder.
const MOD_FILE: &str = "voltex-hud.jar";
const MOD_MARKER: &str = ".voltex-version";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const HUD_MODS: &[&str] = &["Voltex HUD (FPS · CPS · WASD · Right Shift)"];

/// One curated build. `status` is `ready` when the install pipeline supports it.
pub struct Spec {
    pub base: &'static str,
    pub loader: &'static str,
    pub loader_label: &'static str,
    pub mods: &'static [&'static str],
    pub status: &'static str,
    /// Pinned Fabric API build for this base version.
    pub fabric_api: Option<&'static str>,
    /// HUD jar name on the release (`v<app version>`).
    pub mod_asset: &'static str,
    /// Forge installer build id, e.g. `1.8.9-11.15.1.2318-1.8.9`.
    pub forge_build: Option<&'static str>,
    /// SHA-1 of the Forge installer jar, checked before it runs.
    pub forge_sha1: Option<&'static str>,
}

const FABRIC_MODS: &[&str] = &["Fabric API", "Voltex HUD (FPS · CPS · WASD · Right Shift)"];
const FORGE_MODS: &[&str] = &["Forge", "Voltex HUD (FPS · CPS · WASD · Right Shift)"];

/// Fabric does not run on 1.8, so the 1.8.9 build uses Forge.
pub const SPECS: &[Spec] = &[
    Spec {
        base: "1.21.4",
        loader: "fabric",
        loader_label: "Fabric",
        mods: FABRIC_MODS,
        status: "ready",
        fabric_api: Some("0.119.4+1.21.4"),
        mod_asset: "voltex-hud-fabric-1.21.4.jar",
        forge_build: None,
        forge_sha1: None,
    },
    Spec {
        base: "1.20.1",
        loader: "fabric",
        loader_label: "Fabric",
        mods: FABRIC_MODS,
        status: "ready",
        fabric_api: Some("0.92.2+1.20.1"),
        mod_asset: "voltex-hud-fabric-1.20.1.jar",
        forge_build: None,
        forge_sha1: None,
    },
    Spec {
        base: "1.8.9",
        loader: "forge",
        loader_label: "Forge",
        mods: FORGE_MODS,
        status: "ready",
        fabric_api: None,
        mod_asset: "voltex-hud-forge-1.8.9.jar",
        forge_build: Some("1.8.9-11.15.1.2318-1.8.9"),
        forge_sha1: Some("ec0293ff0776b8831f2ed90511bab76e635dda0c"),
    },
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExclusiveVersion {
    /// Id shown in the launcher, also the install folder name.
    pub id: String,
    pub base_version: String,
    pub loader: String,
    pub loader_label: String,
    pub mods: Vec<String>,
    pub status: String,
}

pub fn spec_id(spec: &Spec) -> String {
    format!("voltex-{}-{}", spec.loader, spec.base)
}

pub fn find(id: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|spec| spec_id(spec) == id)
}

pub fn curated() -> Vec<ExclusiveVersion> {
    SPECS
        .iter()
        .map(|spec| ExclusiveVersion {
            id: spec_id(spec),
            base_version: spec.base.to_string(),
            loader: spec.loader.to_string(),
            loader_label: spec.loader_label.to_string(),
            mods: spec.mods.iter().map(|m| m.to_string()).collect(),
            status: spec.status.to_string(),
        })
        .collect()
}

#[tauri::command]
pub fn list_exclusive_versions() -> Result<Vec<ExclusiveVersion>> {
    Ok(curated())
}

/// Folder a build runs from: its own mods live here.
pub fn instance_dir(game_dir: &Path, id: &str) -> PathBuf {
    game_dir.join("instances").join(id)
}

/// Stages of a full exclusive install: the vanilla base, the loader, the HUD mods.
const STAGE_TOTAL: u32 = installer::BASE_STAGES + 2;
const LOADER_STAGE: u32 = installer::BASE_STAGES;
const MODS_STAGE: u32 = installer::BASE_STAGES + 1;
/// The Forge installer normally takes 1–3 minutes; past this it is stopped.
const FORGE_INSTALL_TIMEOUT: Duration = Duration::from_secs(20 * 60);

/// Installs the vanilla base, then the loader (Fabric or Forge), and prepares
/// the instance folder with the HUD mod. `java` (Java 8) is needed for Forge.
///
/// The base and the loader share one progress bar: the base reports its own
/// stages, the loader is the last stage, and "finished" is only sent at the end.
pub async fn install(
    app: &AppHandle,
    client: &reqwest::Client,
    game_dir: &Path,
    spec: &Spec,
    java: Option<&Path>,
    concurrency: usize,
    cancel: &AtomicBool,
) -> Result<InstallReport> {
    if spec.status != "ready" {
        return Err(LauncherError::Other(format!("{} is not available yet", spec_id(spec))));
    }
    let id = spec_id(spec);
    let mut report = installer::install(InstallRequest {
        client,
        app,
        game_dir: game_dir.to_path_buf(),
        version_id: spec.base.to_string(),
        concurrency,
        cancel,
        loader_stage: true,
    })
    .await?;
    let base_json = read_json(&installer::version_json_path(game_dir, spec.base))?;

    let progress = Progress::new(app.clone());
    let stages = STAGE_TOTAL;

    let (profile, loader_label) = match spec.forge_build {
        Some(build) => {
            let java = java.ok_or_else(|| LauncherError::Other("Java 8 is needed to install Forge".into()))?;
            progress.begin_stage("loader", LOADER_STAGE, stages, 1, "Forge installer");
            let profile =
                install_forge_profile(app, client, game_dir, spec, build, java, &progress, cancel).await?;
            (profile, "Forge")
        }
        None => {
            progress.begin_stage("loader", LOADER_STAGE, stages, 1, "Fabric profile");
            log(app, "info", format!("Adding Fabric loader to {id}"));
            let loader = latest_fabric_loader(client, spec.base).await?;
            let profile = fetch_json::<Value>(
                client,
                &format!("{FABRIC_META}/{}/{loader}/profile/json", spec.base),
            )
            .await?;
            progress.advance(1, 0, "Fabric profile");
            (profile, "Fabric")
        }
    };
    let (done, skipped) =
        install_profile(app, client, game_dir, &id, &base_json, &profile, concurrency, cancel, &progress).await?;
    report.downloaded_files += done;
    report.skipped_files += skipped;

    progress.begin_stage("mods", MODS_STAGE, stages, 1, "Voltex HUD mod");
    ensure_mods(app, client, game_dir, spec, Some(&progress), cancel).await?;
    progress.advance(1, 0, "Voltex HUD mod");
    log(app, "info", format!("{loader_label} build {id} is ready"));
    progress.finish();

    report.version_id = id;
    installer::write_marker(game_dir, &report)?;
    Ok(report)
}

/// Writes the merged version json, copies the client jar and natives under the
/// build id, and downloads any loader library that is not on disk yet.
/// Returns (downloaded, skipped) library counts.
async fn install_profile(
    app: &AppHandle,
    client: &reqwest::Client,
    game_dir: &Path,
    id: &str,
    base_json: &Value,
    profile: &Value,
    concurrency: usize,
    cancel: &AtomicBool,
    progress: &Progress,
) -> Result<(u32, u32)> {
    let merged = merge_profile(base_json, profile, id)?;

    let version_dir = game_dir.join("versions").join(id);
    std::fs::create_dir_all(&version_dir)?;
    write_json(&installer::version_json_path(game_dir, id), &merged)?;
    let base_id = base_json.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    std::fs::copy(launch::client_jar_path(game_dir, &base_id), launch::client_jar_path(game_dir, id))?;

    // Natives are looked up by version id, so the copy needs its own folder.
    let base_natives = launch::natives_dir(game_dir, &base_id);
    if base_natives.is_dir() {
        copy_dir(&base_natives, &launch::natives_dir(game_dir, id))?;
    }

    let jobs: Vec<DownloadJob> = fabric_libraries(profile)
        .into_iter()
        .filter_map(|(_name, path, url, sha1, size)| {
            let dest = game_dir.join("libraries").join(&path);
            if dest.is_file() {
                return None;
            }
            let mut job = DownloadJob::new(url, dest);
            job.sha1 = sha1;
            job.size = size;
            Some(job)
        })
        .collect();
    if jobs.is_empty() {
        return Ok((0, 0));
    }
    log(app, "info", format!("Downloading {} loader libraries", jobs.len()));
    progress.begin_stage("loader", LOADER_STAGE, STAGE_TOTAL, jobs.len() as u64, "loader libraries");
    let (done, skipped) = download_batch(client, jobs, concurrency, Some(progress), cancel).await?;
    Ok((done as u32, skipped as u32))
}

/// Downloads the pinned Forge installer, runs it headless into the game folder,
/// and returns the version json it created for this base version.
async fn install_forge_profile(
    app: &AppHandle,
    client: &reqwest::Client,
    game_dir: &Path,
    spec: &Spec,
    build: &str,
    java: &Path,
    progress: &Progress,
    cancel: &AtomicBool,
) -> Result<Value> {
    let expected = spec.forge_sha1.unwrap_or_default();
    let dir = game_dir.join("forge-installers");
    std::fs::create_dir_all(&dir)?;
    let jar = dir.join(format!("forge-{build}-installer.jar"));
    let cached_ok = std::fs::read(&jar).map(|bytes| sha1_hex(&bytes) == expected).unwrap_or(false);
    if !cached_ok {
        let url = format!("https://maven.minecraftforge.net/net/minecraftforge/forge/{build}/forge-{build}-installer.jar");
        progress.set_label("downloading the Forge installer");
        log(app, "info", format!("Downloading the Forge {build} installer"));
        let bytes = fetch_bytes(client, &url).await?;
        let actual = sha1_hex(&bytes);
        if actual != expected {
            return Err(LauncherError::Checksum { path: url, expected: expected.to_string(), actual });
        }
        std::fs::write(&jar, &bytes)?;
    }

    // The installer insists on a launcher_profiles.json; an empty one is enough.
    let profiles = game_dir.join("launcher_profiles.json");
    if !profiles.exists() {
        std::fs::write(&profiles, r#"{"profiles":{}}"#)?;
    }

    progress.set_label("running the Forge installer");
    log(app, "info", "Running the Forge installer. This can take a few minutes.");
    let log_path = dir.join(format!("forge-{build}-install.log"));
    let status = run_forge_installer(java, &jar, game_dir, &log_path, progress, cancel).await?;

    progress.advance(1, 0, "Forge installer finished");
    let text = std::fs::read_to_string(&log_path).unwrap_or_default();
    let lines: Vec<&str> = text.lines().filter(|line| !line.trim().is_empty()).collect();
    for line in lines.iter().rev().take(12).rev() {
        log(app, "info", line.to_string());
    }
    if !status.success() {
        let last = lines.last().copied().unwrap_or("no output, see the forge-installers folder");
        return Err(LauncherError::Other(format!("the Forge installer failed ({status}): {last}")));
    }
    find_forge_version(game_dir, spec.base, build)
}

/// Runs the installer with its output sent to a log file (a full pipe would
/// block the child). Shows elapsed time, honours Cancel and stops after the timeout.
async fn run_forge_installer(
    java: &Path,
    jar: &Path,
    game_dir: &Path,
    log_path: &Path,
    progress: &Progress,
    cancel: &AtomicBool,
) -> Result<std::process::ExitStatus> {
    let log_file = std::fs::File::create(log_path)?;
    let log_copy = log_file.try_clone()?;
    let mut child = crate::proc::command(java)
        .arg("-jar")
        .arg(jar)
        .arg("--installClient")
        .arg(game_dir)
        .current_dir(game_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(log_copy))
        .spawn()
        .map_err(|err| LauncherError::Other(format!("could not start the Forge installer: {err}")))?;

    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(LauncherError::Cancelled);
        }
        if started.elapsed() > FORGE_INSTALL_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            return Err(LauncherError::Other(
                "the Forge installer ran for more than 20 minutes and was stopped".into(),
            ));
        }
        progress.set_label(format!("running the Forge installer · {}s", started.elapsed().as_secs()));
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// Finds the version json the Forge installer wrote, e.g.
/// `1.8.9-forge1.8.9-11.15.1.2318-1.8.9`. The exact name is checked first.
fn find_forge_version(game_dir: &Path, base: &str, build: &str) -> Result<Value> {
    let direct = format!("{base}-forge{build}");
    let direct_path = installer::version_json_path(game_dir, &direct);
    if direct_path.is_file() {
        return read_json(&direct_path);
    }
    // Fallback: any Forge version for this base version that inherits from it.
    for entry in std::fs::read_dir(game_dir.join("versions"))?.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with(&format!("{base}-forge")) {
            continue;
        }
        if let Ok(value) = read_json(&entry.path().join(format!("{name}.json"))) {
            let inherits = value.get("inheritsFrom").and_then(Value::as_str);
            if inherits == Some(base) || inherits.is_none() && value.get("minecraftArguments").is_some() {
                return Ok(value);
            }
        }
    }
    Err(LauncherError::Other(format!(
        "the Forge installer did not create the version {direct}. Check the log in the forge-installers folder."
    )))
}

/// Makes sure the instance has the pinned Fabric API and a HUD jar of this
/// launcher's version. Returns the instance folder to run the game from.
pub async fn prepare_instance(
    app: &AppHandle,
    client: &reqwest::Client,
    game_dir: &Path,
    spec: &Spec,
) -> Result<PathBuf> {
    repair_version_json(&installer::version_json_path(game_dir, &spec_id(spec)))?;
    ensure_mods(app, client, game_dir, spec, None, &AtomicBool::new(false)).await?;
    Ok(instance_dir(game_dir, &spec_id(spec)))
}

/// Makes the instance folder hold the pinned Fabric API and a HUD jar of this
/// launcher's version. Downloads report progress when `progress` is given and
/// can be cancelled. A failed HUD update keeps the jar that is already there.
async fn ensure_mods(
    app: &AppHandle,
    client: &reqwest::Client,
    game_dir: &Path,
    spec: &Spec,
    progress: Option<&Progress>,
    cancel: &AtomicBool,
) -> Result<()> {
    let mods_dir = instance_dir(game_dir, &spec_id(spec)).join("mods");
    std::fs::create_dir_all(&mods_dir)?;

    if let Some(api) = spec.fabric_api {
        let name = format!("fabric-api-{api}.jar");
        let dest = mods_dir.join(&name);
        // Drop other Fabric API builds: two of them stop the game from starting.
        if let Ok(entries) = std::fs::read_dir(&mods_dir) {
            for entry in entries.flatten() {
                let file = entry.file_name().to_string_lossy().to_string();
                if file.starts_with("fabric-api-") && file != name {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
        if !dest.is_file() {
            let url = format!("{FABRIC_MAVEN}net/fabricmc/fabric-api/fabric-api/{api}/{name}");
            download_file(client, &DownloadJob::new(url, dest), progress, cancel).await?;
        }
    }

    let mod_path = mods_dir.join(MOD_FILE);
    let marker = mods_dir.join(MOD_MARKER);
    let current = std::fs::read_to_string(&marker).unwrap_or_default();
    if current.trim() != APP_VERSION || !mod_path.is_file() {
        let url = format!("{RELEASE_BASE}/v{APP_VERSION}/{}", spec.mod_asset);
        // Download beside the old jar and swap only when complete, so a failed
        // download never leaves a broken or missing HUD mod behind.
        let staging = mods_dir.join(format!("{MOD_FILE}.download"));
        match download_file(client, &DownloadJob::new(url, staging.clone()), progress, cancel).await {
            Ok(_) => {
                std::fs::rename(&staging, &mod_path)?;
                std::fs::write(&marker, APP_VERSION)?;
                log(app, "info", format!("Voltex HUD {APP_VERSION} is in place ({})", HUD_MODS[0]));
            }
            Err(LauncherError::Cancelled) => return Err(LauncherError::Cancelled),
            Err(err) if mod_path.is_file() => {
                let _ = std::fs::remove_file(&staging);
                log(app, "warn", format!("Could not update Voltex HUD: {err}"));
            }
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

async fn latest_fabric_loader(client: &reqwest::Client, base: &str) -> Result<String> {
    let list: Vec<Value> = fetch_json(client, &format!("{FABRIC_META}/{base}")).await?;
    list.iter()
        .find(|entry| entry["loader"]["stable"].as_bool() == Some(true))
        .and_then(|entry| entry["loader"]["version"].as_str())
        .map(str::to_string)
        .ok_or_else(|| LauncherError::Other(format!("no stable Fabric loader for {base}")))
}

fn read_json(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

fn write_json(path: &Path, value: &Value) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Libraries from a Fabric profile as (name, maven path, url, sha1, size).
fn fabric_libraries(profile: &Value) -> Vec<(String, String, String, Option<String>, Option<u64>)> {
    profile
        .get("libraries")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|lib| {
                    let name = lib.get("name")?.as_str()?;
                    let path = maven_path_from_name(name);
                    let base = lib
                        .get("url")
                        .and_then(Value::as_str)
                        .unwrap_or(FABRIC_MAVEN)
                        .trim_end_matches('/');
                    let url = format!("{base}/{path}");
                    let sha1 = lib.get("sha1").and_then(Value::as_str).map(str::to_string);
                    let size = lib.get("size").and_then(Value::as_u64);
                    Some((name.to_string(), path, url, sha1, size))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Splits a maven name into (group:artifact[:classifier], version).
fn split_library_name(name: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let key = match parts.get(3) {
        Some(classifier) => format!("{}:{}:{}", parts[0], parts[1], classifier),
        None => format!("{}:{}", parts[0], parts[1]),
    };
    Some((key, parts[2].to_string()))
}

/// Compares versions by their numeric parts: "9.10.1" > "9.6".
fn version_is_newer(candidate: &str, current: &str) -> bool {
    let numbers = |v: &str| -> Vec<u64> {
        v.split(|c: char| !c.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect()
    };
    numbers(candidate) > numbers(current)
}

/// Keeps one library per group:artifact. Two copies of the same library on the
/// classpath (for example vanilla ASM 9.6 and the Fabric loader's ASM 9.10.1)
/// stop Fabric from starting, so the newer version wins.
pub fn dedupe_libraries(libraries: Vec<Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::with_capacity(libraries.len());
    let mut index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for lib in libraries {
        let parsed = lib.get("name").and_then(Value::as_str).and_then(split_library_name);
        let Some((key, version)) = parsed else {
            out.push(lib);
            continue;
        };
        match index.get(&key).copied() {
            Some(position) => {
                let current = out[position]
                    .get("name")
                    .and_then(Value::as_str)
                    .and_then(split_library_name)
                    .map(|(_, v)| v)
                    .unwrap_or_default();
                if version_is_newer(&version, &current) {
                    out[position] = lib;
                }
            }
            None => {
                index.insert(key, out.len());
                out.push(lib);
            }
        }
    }
    out
}

/// Repairs an install made by an older launcher: rewrites the merged version
/// json so each library appears once. Cheap and offline; does nothing when the
/// json is already clean.
fn repair_version_json(path: &Path) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let mut value = read_json(path)?;
    let Some(list) = value.get("libraries").and_then(Value::as_array).cloned() else {
        return Ok(());
    };
    let deduped = dedupe_libraries(list.clone());
    if deduped.len() != list.len() {
        value["libraries"] = json!(deduped);
        write_json(path, &value)?;
    }
    Ok(())
}

/// Combines a vanilla version json with a Fabric profile into one standalone
/// version json (no `inheritsFrom`), so the normal launch path can run it.
pub fn merge_profile(base: &Value, profile: &Value, id: &str) -> Result<Value> {
    let mut merged = base.clone();
    merged["id"] = json!(id);
    if let Some(main) = profile.get("mainClass").and_then(Value::as_str) {
        merged["mainClass"] = json!(main);
    }

    let mut libraries: Vec<Value> = base
        .get("libraries")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (name, path, url, sha1, size) in fabric_libraries(profile) {
        libraries.push(json!({
            "name": name,
            "downloads": { "artifact": { "path": path, "url": url, "sha1": sha1, "size": size } }
        }));
    }
    merged["libraries"] = json!(dedupe_libraries(libraries));

    let mut arguments = match base.get("arguments") {
        Some(value) if value.is_object() => value.clone(),
        _ => json!({ "game": [], "jvm": [] }),
    };
    for key in ["game", "jvm"] {
        let mut list: Vec<Value> = arguments
            .get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if let Some(extra) = profile.pointer(&format!("/arguments/{key}")).and_then(Value::as_array) {
            // Old Fabric profiles carried a placeholder JVM flag that must not reach java.
            list.extend(
                extra
                    .iter()
                    .filter(|arg| !arg.as_str().is_some_and(|s| s.contains("FabricMcEmu")))
                    .cloned(),
            );
        }
        arguments[key] = json!(list);
    }
    if base.get("arguments").is_some() || profile.get("arguments").is_some() {
        merged["arguments"] = arguments;
    }
    // Forge 1.8.9 (and other legacy profiles) carry the full game argument string.
    if let Some(legacy) = profile.get("minecraftArguments").and_then(Value::as_str) {
        merged["minecraftArguments"] = json!(legacy);
    }

    if let Some(object) = merged.as_object_mut() {
        object.remove("inheritsFrom");
    }
    Ok(merged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_library_version_replaces_vanilla_copy() {
        let libs = vec![
            json!({ "name": "org.ow2.asm:asm:9.6" }),
            json!({ "name": "com.example:other:1.0" }),
            json!({ "name": "org.ow2.asm:asm:9.10.1" }),
        ];
        let out = dedupe_libraries(libs);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0]["name"], "org.ow2.asm:asm:9.10.1");
        assert_eq!(out[1]["name"], "com.example:other:1.0");
    }

    #[test]
    fn classifiers_are_separate_libraries() {
        let libs = vec![
            json!({ "name": "org.lwjgl:lwjgl:3.3.3" }),
            json!({ "name": "org.lwjgl:lwjgl:3.3.3:natives-windows" }),
        ];
        assert_eq!(dedupe_libraries(libs).len(), 2);
    }

    #[test]
    fn merge_keeps_base_and_adds_fabric() {
        let base = json!({
            "id": "1.21.4",
            "mainClass": "net.minecraft.client.main.Main",
            "libraries": [{ "name": "com.example:base:1.0", "downloads": {} }],
            "arguments": { "game": ["--demo"], "jvm": ["-Xss1M"] }
        });
        let profile = json!({
            "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
            "libraries": [
                { "name": "net.fabricmc:fabric-loader:0.20.1", "url": "https://maven.fabricmc.net/" },
                { "name": "com.example:base:1.0", "url": "https://maven.fabricmc.net/" }
            ],
            "arguments": { "jvm": ["-DFabricMcEmu= net.minecraft.client.main.Main "], "game": [] }
        });
        let merged = merge_profile(&base, &profile, "voltex-fabric-1.21.4").unwrap();
        assert_eq!(merged["id"], "voltex-fabric-1.21.4");
        assert_eq!(merged["mainClass"], "net.fabricmc.loader.impl.launch.knot.KnotClient");
        assert_eq!(merged["libraries"].as_array().unwrap().len(), 2);
        assert_eq!(merged["arguments"]["game"], json!(["--demo"]));
        assert_eq!(merged["arguments"]["jvm"], json!(["-Xss1M"]));
    }
}
