//! Curated "Exclusive" builds: a vanilla base, a mod loader, Fabric API and
//! the Voltex HUD mod.
//!
//! The HUD jar is published with every launcher release, so each launcher
//! fetches the jar that matches its own version. The mod is refreshed when the
//! launcher updates and before every launch. Each build runs from its own
//! folder (`instances/<id>`), so its mods never reach vanilla versions.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use serde::Serialize;
use serde_json::{json, Value};
use tauri::AppHandle;

use crate::error::{LauncherError, Result};
use crate::events::log;
use crate::minecraft::installer::{self, InstallReport, InstallRequest};
use crate::minecraft::launch;
use crate::minecraft::version::maven_path_from_name;
use crate::net::{download_batch, fetch_bytes, fetch_json, DownloadJob};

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
    },
    Spec {
        base: "1.20.1",
        loader: "fabric",
        loader_label: "Fabric",
        mods: FABRIC_MODS,
        status: "ready",
        fabric_api: Some("0.92.2+1.20.1"),
        mod_asset: "voltex-hud-fabric-1.20.1.jar",
    },
    Spec {
        base: "1.8.9",
        loader: "forge",
        loader_label: "Forge",
        mods: FORGE_MODS,
        status: "planned",
        fabric_api: None,
        mod_asset: "voltex-hud-forge-1.8.9.jar",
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

/// Installs the vanilla base, adds the Fabric loader and its libraries, and
/// prepares the instance folder with Fabric API and the HUD mod.
pub async fn install(
    app: &AppHandle,
    client: &reqwest::Client,
    game_dir: &Path,
    spec: &Spec,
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
    })
    .await?;

    log(app, "info", format!("Adding Fabric loader to {id}"));
    let loader = latest_fabric_loader(client, spec.base).await?;
    let profile: Value = fetch_json(
        client,
        &format!("{FABRIC_META}/{}/{loader}/profile/json", spec.base),
    )
    .await?;

    let base_json = read_json(&installer::version_json_path(game_dir, spec.base))?;
    let merged = merge_profile(&base_json, &profile, &id)?;

    let version_dir = game_dir.join("versions").join(&id);
    std::fs::create_dir_all(&version_dir)?;
    write_json(&installer::version_json_path(game_dir, &id), &merged)?;
    std::fs::copy(
        launch::client_jar_path(game_dir, spec.base),
        launch::client_jar_path(game_dir, &id),
    )?;

    // Natives are looked up by version id, so the copy needs its own folder.
    let base_natives = launch::natives_dir(game_dir, spec.base);
    if base_natives.is_dir() {
        copy_dir(&base_natives, &launch::natives_dir(game_dir, &id))?;
    }

    let jobs: Vec<DownloadJob> = fabric_libraries(&profile)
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
    if !jobs.is_empty() {
        log(app, "info", format!("Downloading {} Fabric libraries", jobs.len()));
        download_batch(client, jobs, concurrency, None, cancel).await?;
    }

    ensure_mods(app, client, game_dir, spec).await?;

    report.version_id = id;
    installer::write_marker(game_dir, &report)?;
    Ok(report)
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
    ensure_mods(app, client, game_dir, spec).await?;
    Ok(instance_dir(game_dir, &spec_id(spec)))
}

async fn ensure_mods(app: &AppHandle, client: &reqwest::Client, game_dir: &Path, spec: &Spec) -> Result<()> {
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
            let bytes = fetch_bytes(client, &url).await?;
            std::fs::write(&dest, bytes)?;
        }
    }

    let mod_path = mods_dir.join(MOD_FILE);
    let marker = mods_dir.join(MOD_MARKER);
    let current = std::fs::read_to_string(&marker).unwrap_or_default();
    if current.trim() != APP_VERSION || !mod_path.is_file() {
        let url = format!("{RELEASE_BASE}/v{APP_VERSION}/{}", spec.mod_asset);
        match fetch_bytes(client, &url).await {
            Ok(bytes) => {
                std::fs::write(&mod_path, bytes)?;
                std::fs::write(&marker, APP_VERSION)?;
                log(app, "info", format!("Voltex HUD {APP_VERSION} is in place ({})", HUD_MODS[0]));
            }
            Err(err) if mod_path.is_file() => {
                // Offline or no release yet: keep the jar that is already there.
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
    merged["arguments"] = arguments;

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
