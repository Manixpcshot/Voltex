//! Mod manager: search Modrinth or CurseForge, download a mod into a profile's
//! folder, and pull in its required dependencies automatically.
//!
//! Modrinth needs no key. CurseForge needs the user's own API key, stored in
//! launcher settings (`curseforge_api_key`); it is sent only as the `x-api-key`
//! header and is never logged.

use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use serde::Serialize;
use serde_json::Value;
use tauri::State;

use crate::commands::AppState;
use crate::error::{LauncherError, Result};
use crate::net::{download_file, fetch_json, DownloadJob};
use crate::profiles::{self, InstalledMod, Profile, ProfileStore};

const MODRINTH: &str = "https://api.modrinth.com/v2";
const CURSEFORGE: &str = "https://api.curseforge.com/v1";
const CF_GAME_MINECRAFT: u32 = 432;
/// CurseForge class id for "Mods" under Minecraft.
const CF_CLASS_MODS: u32 = 6;
/// Fabric API ids on each provider. Voltex Fabric builds already ship the
/// matching Fabric API jar, so a second copy would break the game start.
const MODRINTH_FABRIC_API: &str = "P7dR8mSH";
const CURSEFORGE_FABRIC_API: &str = "306612";

/// True when the project is something the launcher already provides.
fn is_bundled(provider: &str, project_id: &str, loader: &str) -> bool {
    loader == "fabric"
        && ((provider == "modrinth" && project_id == MODRINTH_FABRIC_API)
            || (provider == "curseforge" && project_id == CURSEFORGE_FABRIC_API))
}

/// Safety cap so a dependency loop or a huge tree cannot run away.
const MAX_MODS_PER_INSTALL: usize = 30;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModHit {
    pub provider: String,
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
}

fn settings_snapshot(state: &State<'_, AppState>) -> crate::settings::Settings {
    match state.settings.lock() {
        Ok(guard) => guard.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    }
}

/// Percent-encodes a query-string value (RFC 3986 unreserved characters pass).
fn enc(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn cf_loader_type(loader: &str) -> Option<u32> {
    match loader {
        "forge" => Some(1),
        "fabric" => Some(4),
        _ => None,
    }
}

fn check_loader(loader: &str) -> Result<()> {
    if matches!(loader, "fabric" | "forge") {
        Ok(())
    } else {
        Err(LauncherError::Other(
            "mods need a Fabric or Forge profile; vanilla profiles cannot load them".into(),
        ))
    }
}

fn check_provider(provider: &str) -> Result<()> {
    if matches!(provider, "modrinth" | "curseforge") {
        Ok(())
    } else {
        Err(LauncherError::Other(format!("unknown mod source: {provider}")))
    }
}

fn api_key(settings: &crate::settings::Settings) -> Result<String> {
    let key = settings.curseforge_api_key.trim().to_string();
    if key.is_empty() {
        return Err(LauncherError::Other(
            "add your CurseForge API key in Settings first (get one at console.curseforge.com)".into(),
        ));
    }
    Ok(key)
}

/// GET from the CurseForge API with the user's key, with readable errors.
async fn cf_get(client: &reqwest::Client, key: &str, url: &str) -> Result<Value> {
    let response = client
        .get(url)
        .header("x-api-key", key)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|err| LauncherError::Network(err.to_string()))?;
    match response.status().as_u16() {
        200..=299 => {
            let bytes = response
                .bytes()
                .await
                .map_err(|err| LauncherError::Network(err.to_string()))?;
            Ok(serde_json::from_slice(&bytes)?)
        }
        401 | 403 => Err(LauncherError::Other(
            "CurseForge rejected the API key. Check it in Settings.".into(),
        )),
        429 => Err(LauncherError::Other(
            "CurseForge rate limit reached. Try again in a minute.".into(),
        )),
        code => Err(LauncherError::Network(format!("CurseForge returned HTTP {code}"))),
    }
}

// ---------- search ----------

#[tauri::command]
pub async fn search_mods(
    state: State<'_, AppState>,
    provider: String,
    query: String,
    game_version: String,
    loader: String,
) -> Result<Vec<ModHit>> {
    check_provider(&provider)?;
    check_loader(&loader)?;
    let client = state.client.clone();
    let query = query.trim().to_string();
    if query.is_empty() {
        return Ok(Vec::new());
    }

    if provider == "modrinth" {
        let facets = format!(
            "[[\"project_type:mod\"],[\"versions:{game_version}\"],[\"categories:{loader}\"]]"
        );
        let url = format!(
            "{MODRINTH}/search?query={}&facets={}&limit=20",
            enc(&query),
            enc(&facets)
        );
        let body: Value = fetch_json(&client, &url).await?;
        let hits = body["hits"].as_array().cloned().unwrap_or_default();
        return Ok(hits
            .iter()
            .filter_map(|hit| {
                Some(ModHit {
                    provider: "modrinth".into(),
                    project_id: hit["project_id"].as_str()?.to_string(),
                    title: hit["title"].as_str().unwrap_or_default().to_string(),
                    description: hit["description"].as_str().unwrap_or_default().to_string(),
                    icon_url: hit["icon_url"].as_str().filter(|s| !s.is_empty()).map(String::from),
                    downloads: hit["downloads"].as_u64().unwrap_or(0),
                })
            })
            .collect());
    }

    let settings = settings_snapshot(&state);
    let key = api_key(&settings)?;
    let mut url = format!(
        "{CURSEFORGE}/mods/search?gameId={CF_GAME_MINECRAFT}&classId={CF_CLASS_MODS}&searchFilter={}&gameVersion={}&pageSize=20",
        enc(&query),
        enc(&game_version)
    );
    if let Some(kind) = cf_loader_type(&loader) {
        url.push_str(&format!("&modLoaderType={kind}"));
    }
    let body = cf_get(&client, &key, &url).await?;
    let data = body["data"].as_array().cloned().unwrap_or_default();
    Ok(data
        .iter()
        .filter_map(|item| {
            Some(ModHit {
                provider: "curseforge".into(),
                project_id: item["id"].as_u64()?.to_string(),
                title: item["name"].as_str().unwrap_or_default().to_string(),
                description: item["summary"].as_str().unwrap_or_default().to_string(),
                icon_url: item["logo"]["thumbnailUrl"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(String::from),
                downloads: item["downloadCount"].as_f64().unwrap_or(0.0) as u64,
            })
        })
        .collect())
}

// ---------- resolving a mod and its required dependencies ----------

/// One concrete file to download, plus the dependencies it requires.
struct Resolved {
    provider: String,
    project_id: String,
    title: String,
    version_name: String,
    file_name: String,
    url: String,
    sha1: Option<String>,
    /// (provider, project id) of each required dependency.
    requires: Vec<(String, String)>,
}

/// Picks the file to download from a Modrinth version object.
fn modrinth_resolved(version: &Value, title: &str) -> Result<Resolved> {
    let files = version["files"].as_array().cloned().unwrap_or_default();
    let file = files
        .iter()
        .find(|file| file["primary"].as_bool() == Some(true))
        .or_else(|| files.first())
        .ok_or_else(|| LauncherError::NotFound(format!("{title} has no downloadable file")))?;
    let requires = version["dependencies"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter(|dep| dep["dependency_type"].as_str() == Some("required"))
        .filter_map(|dep| dep["project_id"].as_str().map(|id| ("modrinth".to_string(), id.to_string())))
        .collect();
    Ok(Resolved {
        provider: "modrinth".into(),
        project_id: version["project_id"].as_str().unwrap_or_default().to_string(),
        title: title.to_string(),
        version_name: version["version_number"].as_str().unwrap_or_default().to_string(),
        file_name: safe_name(file["filename"].as_str().unwrap_or("mod.jar")),
        url: file["url"].as_str().unwrap_or_default().to_string(),
        sha1: file["hashes"]["sha1"].as_str().map(String::from),
        requires,
    })
}

async fn resolve_modrinth(
    client: &reqwest::Client,
    project_id: &str,
    game_version: &str,
    loader: &str,
) -> Result<Resolved> {
    let project: Value = fetch_json(client, &format!("{MODRINTH}/project/{}", enc(project_id))).await?;
    let title = project["title"].as_str().unwrap_or(project_id).to_string();
    let url = format!(
        "{MODRINTH}/project/{}/version?loaders={}&game_versions={}",
        enc(project_id),
        enc(&format!("[\"{loader}\"]")),
        enc(&format!("[\"{game_version}\"]"))
    );
    let versions: Vec<Value> = fetch_json(client, &url).await?;
    // Modrinth lists newest first; take the first one that has a file.
    let version = versions
        .iter()
        .find(|version| version["files"].as_array().is_some_and(|f| !f.is_empty()))
        .ok_or_else(|| {
            LauncherError::NotFound(format!("{title} has no {loader} build for Minecraft {game_version}"))
        })?;
    modrinth_resolved(version, &title)
}

async fn resolve_curseforge(
    client: &reqwest::Client,
    key: &str,
    mod_id: &str,
    game_version: &str,
    loader: &str,
) -> Result<Resolved> {
    let mod_info = cf_get(client, key, &format!("{CURSEFORGE}/mods/{}", enc(mod_id))).await?;
    let title = mod_info["data"]["name"].as_str().unwrap_or(mod_id).to_string();
    let mut url = format!(
        "{CURSEFORGE}/mods/{}/files?gameVersion={}&pageSize=50",
        enc(mod_id),
        enc(game_version)
    );
    if let Some(kind) = cf_loader_type(loader) {
        url.push_str(&format!("&modLoaderType={kind}"));
    }
    let body = cf_get(client, key, &url).await?;
    let files = body["data"].as_array().cloned().unwrap_or_default();
    // Newest release first; fall back to any file if there is no release.
    let mut candidates: Vec<&Value> = files
        .iter()
        .filter(|file| file["releaseType"].as_u64() == Some(1))
        .collect();
    if candidates.is_empty() {
        candidates = files.iter().collect();
    }
    candidates.sort_by(|a, b| {
        b["fileDate"].as_str().unwrap_or("").cmp(a["fileDate"].as_str().unwrap_or(""))
    });
    let file = candidates
        .first()
        .ok_or_else(|| LauncherError::NotFound(format!("{title} has no {loader} build for Minecraft {game_version}")))?;

    let download = file["downloadUrl"].as_str().filter(|s| !s.is_empty()).ok_or_else(|| {
        LauncherError::Other(format!(
            "the author of {title} turned off third-party downloads. Download it from CurseForge and put the jar in the profile's mods folder."
        ))
    })?;
    let requires = file["dependencies"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter(|dep| dep["relationType"].as_u64() == Some(3))
        .filter_map(|dep| dep["modId"].as_u64().map(|id| ("curseforge".to_string(), id.to_string())))
        .collect();
    let sha1 = file["hashes"]
        .as_array()
        .and_then(|hashes| hashes.iter().find(|h| h["algo"].as_u64() == Some(1)))
        .and_then(|h| h["value"].as_str())
        .map(String::from);
    Ok(Resolved {
        provider: "curseforge".into(),
        project_id: mod_id.to_string(),
        title,
        version_name: file["displayName"].as_str().unwrap_or_default().to_string(),
        file_name: safe_name(file["fileName"].as_str().unwrap_or("mod.jar")),
        url: download.to_string(),
        sha1,
        requires,
    })
}

/// Keeps only the file name, so a crafted name cannot write outside the mods folder.
fn safe_name(raw: &str) -> String {
    Path::new(raw)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .filter(|name| !name.is_empty() && name.ends_with(".jar"))
        .unwrap_or_else(|| "mod.jar".to_string())
}

/// Resolves one (provider, project) pair to a downloadable file.
async fn resolve_one(
    client: &reqwest::Client,
    settings: &crate::settings::Settings,
    provider: &str,
    project_id: &str,
    game_version: &str,
    loader: &str,
) -> Result<Resolved> {
    match provider {
        "modrinth" => resolve_modrinth(client, project_id, game_version, loader).await,
        _ => {
            let key = api_key(settings)?;
            resolve_curseforge(client, &key, project_id, game_version, loader).await
        }
    }
}

/// Resolves the whole dependency tree. Required dependencies come after the
/// mod that needs them; each project appears once.
async fn resolve_tree(
    client: &reqwest::Client,
    settings: &crate::settings::Settings,
    root_provider: &str,
    root_project: &str,
    game_version: &str,
    loader: &str,
    already: &HashSet<(String, String)>,
) -> Result<Vec<(Resolved, bool)>> {
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut queue: VecDeque<(String, String, bool)> = VecDeque::new();
    queue.push_back((root_provider.to_string(), root_project.to_string(), false));
    let mut out: Vec<(Resolved, bool)> = Vec::new();

    while let Some((provider, project, dependency)) = queue.pop_front() {
        if !seen.insert((provider.clone(), project.clone())) {
            continue;
        }
        if dependency && (is_bundled(&provider, &project, loader) || already.contains(&(provider.clone(), project.clone()))) {
            continue;
        }
        if out.len() >= MAX_MODS_PER_INSTALL {
            return Err(LauncherError::Other(format!(
                "this mod needs more than {MAX_MODS_PER_INSTALL} dependencies; install the rest by hand"
            )));
        }
        let resolved = resolve_one(client, settings, &provider, &project, game_version, loader).await?;
        for (dep_provider, dep_project) in &resolved.requires {
            if !seen.contains(&(dep_provider.clone(), dep_project.clone())) {
                queue.push_back((dep_provider.clone(), dep_project.clone(), true));
            }
        }
        out.push((resolved, dependency));
    }
    Ok(out)
}

// ---------- install / remove ----------

fn game_dir(state: &State<'_, AppState>) -> Result<PathBuf> {
    settings_snapshot(state).game_dir_path()
}

fn load_profile(store: &ProfileStore, profile_id: &str) -> Result<Profile> {
    store
        .profiles
        .iter()
        .find(|profile| profile.id == profile_id)
        .cloned()
        .ok_or_else(|| LauncherError::NotFound(format!("profile {profile_id} does not exist")))
}

#[tauri::command]
pub async fn install_mod(
    state: State<'_, AppState>,
    profile_id: String,
    provider: String,
    project_id: String,
) -> Result<Profile> {
    check_provider(&provider)?;
    let mut store = profiles::load();
    let mut profile = load_profile(&store, &profile_id)?;
    check_loader(&profile.loader)?;

    if is_bundled(&provider, &project_id, &profile.loader) {
        return Err(LauncherError::Other(
            "Fabric API is already included in Voltex Fabric builds".into(),
        ));
    }

    let client = state.client.clone();
    let settings = settings_snapshot(&state);
    let game_dir = settings.game_dir_path()?;
    let mods_dir = profiles::profile_mods_dir(&game_dir, &profile.id);
    std::fs::create_dir_all(&mods_dir)?;

    // Dependencies the profile already has are not fetched again.
    let already: HashSet<(String, String)> = profile
        .mods
        .iter()
        .map(|m| (m.provider.clone(), m.project_id.clone()))
        .collect();

    let tree = resolve_tree(
        &client,
        &settings,
        &provider,
        &project_id,
        &profile.game_version,
        &profile.loader,
        &already,
    )
    .await?;

    // Download everything first; only then record it in the profile.
    let cancel = AtomicBool::new(false);
    for (resolved, _) in &tree {
        let job = DownloadJob {
            url: resolved.url.clone(),
            dest: mods_dir.join(&resolved.file_name),
            sha1: resolved.sha1.clone(),
            size: None,
            label: resolved.file_name.clone(),
        };
        download_file(&client, &job, None, &cancel).await?;
    }

    for (resolved, dependency) in tree {
        // Replace an older copy of the same project (e.g. after an update).
        let previous: Vec<InstalledMod> = profile
            .mods
            .iter()
            .filter(|m| m.provider == resolved.provider && m.project_id == resolved.project_id)
            .cloned()
            .collect();
        for old in previous {
            if old.file_name != resolved.file_name {
                profiles::remove_jar(&game_dir, &profile, &old.file_name);
            }
        }
        profile
            .mods
            .retain(|m| !(m.provider == resolved.provider && m.project_id == resolved.project_id));
        profile.mods.push(InstalledMod {
            provider: resolved.provider,
            project_id: resolved.project_id,
            title: resolved.title,
            version_name: resolved.version_name,
            file_name: resolved.file_name,
            dependency,
        });
    }

    let slot = profiles::find_mut(&mut store, &profile_id)?;
    *slot = profile.clone();
    profiles::save(&store)?;
    if store.active_id.as_deref() == Some(profile_id.as_str()) {
        profiles::apply_to_run_dir(&game_dir, &store, Some(&profile), &profile.version_id)?;
    }
    Ok(profile)
}

#[tauri::command]
pub fn remove_mod(
    state: State<'_, AppState>,
    profile_id: String,
    provider: String,
    project_id: String,
) -> Result<Profile> {
    let game_dir = game_dir(&state)?;
    let mut store = profiles::load();
    let profile = profiles::find_mut(&mut store, &profile_id)?;
    let removed: Vec<InstalledMod> = profile
        .mods
        .iter()
        .filter(|m| m.provider == provider && m.project_id == project_id)
        .cloned()
        .collect();
    if removed.is_empty() {
        return Err(LauncherError::NotFound("that mod is not in this profile".into()));
    }
    profile
        .mods
        .retain(|m| !(m.provider == provider && m.project_id == project_id));
    let snapshot = profile.clone();
    for old in &removed {
        profiles::remove_jar(&game_dir, &snapshot, &old.file_name);
    }
    profiles::save(&store)?;
    Ok(snapshot)
}

// ---------- Voltex HUD (direct download) ----------

/// Provider id used for the Voltex HUD in a profile's mod list. It is not a
/// search provider: the jar comes straight from the Voltex GitHub release.
const VOLTEX_PROVIDER: &str = "voltex";
const VOLTEX_PROJECT: &str = "voltex-hud";
const VOLTEX_RELEASES: &str = "https://github.com/Manixpcshot/Voltex/releases/latest/download";

/// The Voltex HUD jar published for a loader and game version. None when no
/// build exists for that combination.
fn voltex_hud_asset(loader: &str, game_version: &str) -> Option<&'static str> {
    match (loader, game_version) {
        ("forge", "1.8.9") => Some("voltex-hud-forge-1.8.9.jar"),
        ("fabric", "1.21.4") => Some("voltex-hud-fabric-1.21.4.jar"),
        ("fabric", "1.20.1") => Some("voltex-hud-fabric-1.20.1.jar"),
        _ => None,
    }
}

/// Lists which profiles can take the Voltex HUD, so the UI can explain why not.
#[tauri::command]
pub fn voltex_hud_available(loader: String, game_version: String) -> bool {
    voltex_hud_asset(&loader, &game_version).is_some()
}

#[tauri::command]
pub async fn install_voltex_hud(state: State<'_, AppState>, profile_id: String) -> Result<Profile> {
    let mut store = profiles::load();
    let mut profile = load_profile(&store, &profile_id)?;
    let asset = voltex_hud_asset(&profile.loader, &profile.game_version).ok_or_else(|| {
        LauncherError::Other(format!(
            "there is no Voltex HUD build for {} {}",
            profile.loader, profile.game_version
        ))
    })?;

    let client = state.client.clone();
    let game_dir = game_dir(&state)?;
    let mods_dir = profiles::profile_mods_dir(&game_dir, &profile.id);
    std::fs::create_dir_all(&mods_dir)?;

    // The release jar has no checksum here. download_file skips an existing file
    // when there is no checksum, so download to a temporary name and then replace.
    let temp = mods_dir.join(format!("{asset}.part"));
    let _ = std::fs::remove_file(&temp);
    let cancel = AtomicBool::new(false);
    let job = DownloadJob {
        url: format!("{VOLTEX_RELEASES}/{asset}"),
        dest: temp.clone(),
        sha1: None,
        size: None,
        label: asset.to_string(),
    };
    download_file(&client, &job, None, &cancel).await?;
    std::fs::rename(&temp, mods_dir.join(asset))?;

    // Drop an older Voltex HUD jar if its file name differs (for example a different loader).
    let previous: Vec<InstalledMod> = profile
        .mods
        .iter()
        .filter(|m| m.provider == VOLTEX_PROVIDER && m.file_name != asset)
        .cloned()
        .collect();
    for old in &previous {
        profiles::remove_jar(&game_dir, &profile, &old.file_name);
    }
    profile.mods.retain(|m| m.provider != VOLTEX_PROVIDER);
    profile.mods.push(InstalledMod {
        provider: VOLTEX_PROVIDER.to_string(),
        project_id: VOLTEX_PROJECT.to_string(),
        title: "Voltex HUD".to_string(),
        version_name: "latest".to_string(),
        file_name: asset.to_string(),
        dependency: false,
    });

    let slot = profiles::find_mut(&mut store, &profile_id)?;
    *slot = profile.clone();
    profiles::save(&store)?;
    if store.active_id.as_deref() == Some(profile_id.as_str()) {
        profiles::apply_to_run_dir(&game_dir, &store, Some(&profile), &profile.version_id)?;
    }
    Ok(profile)
}

// ---------- profiles ----------

#[tauri::command]
pub fn list_profiles() -> Result<ProfileStore> {
    Ok(profiles::load())
}

#[tauri::command]
pub fn create_profile(
    name: String,
    game_version: String,
    loader: String,
    version_id: String,
) -> Result<Profile> {
    let name = name.trim().to_string();
    if name.is_empty() || name.chars().count() > 40 {
        return Err(LauncherError::Other("the profile name must be 1 to 40 characters".into()));
    }
    if !matches!(loader.as_str(), "fabric" | "forge" | "vanilla") {
        return Err(LauncherError::Other("choose Fabric, Forge or vanilla".into()));
    }
    let mut store = profiles::load();
    let now = profiles::now_millis();
    let profile = Profile {
        id: profiles::new_id(now),
        name,
        game_version,
        loader,
        version_id,
        mods: Vec::new(),
        created_at: now,
    };
    store.profiles.push(profile.clone());
    profiles::save(&store)?;
    Ok(profile)
}

#[tauri::command]
pub fn delete_profile(state: State<'_, AppState>, profile_id: String) -> Result<ProfileStore> {
    let game_dir = game_dir(&state)?;
    let mut store = profiles::load();
    let Some(removed) = store.profiles.iter().find(|p| p.id == profile_id).cloned() else {
        return Err(LauncherError::NotFound(format!("profile {profile_id} does not exist")));
    };
    // Take its jars out of the game folder first, if they are there.
    for installed in &removed.mods {
        profiles::remove_jar(&game_dir, &removed, &installed.file_name);
    }
    store.profiles.retain(|profile| profile.id != profile_id);
    if store.active_id.as_deref() == Some(profile_id.as_str()) {
        store.active_id = None;
        profiles::apply_to_run_dir(&game_dir, &store, None, &removed.version_id)?;
    }
    let _ = std::fs::remove_dir_all(game_dir.join("profiles").join(&profile_id));
    profiles::save(&store)?;
    Ok(store)
}

/// Makes a profile the active one and copies its mods into the folder the
/// game runs from. Pass no id to deactivate.
#[tauri::command]
pub fn set_active_profile(state: State<'_, AppState>, profile_id: Option<String>) -> Result<ProfileStore> {
    let game_dir = game_dir(&state)?;
    let mut store = profiles::load();
    let next = match &profile_id {
        Some(id) => Some(load_profile(&store, id)?),
        None => None,
    };
    // The profile that was in use before: clear its jars if the game folder changes.
    let previous = store
        .active_id
        .as_deref()
        .and_then(|id| store.profiles.iter().find(|p| p.id == id).cloned());
    if let Some(prev) = &previous {
        if next.as_ref().map_or(true, |n| n.version_id != prev.version_id) {
            profiles::apply_to_run_dir(&game_dir, &store, None, &prev.version_id)?;
        }
    }
    if let Some(profile) = &next {
        profiles::apply_to_run_dir(&game_dir, &store, Some(profile), &profile.version_id)?;
    }
    store.active_id = profile_id;
    profiles::save(&store)?;
    Ok(store)
}

/// Called before the game starts: if the active profile runs this version,
/// its mods are copied in. Returns how many jars were copied.
pub fn apply_active_profile(game_dir: &Path, version_id: &str) -> Result<usize> {
    let store = profiles::load();
    let Some(active) = store.active_id.as_deref() else {
        return Ok(0);
    };
    let Some(profile) = store.profiles.iter().find(|p| p.id == active) else {
        return Ok(0);
    };
    if profile.version_id != version_id {
        return Ok(0);
    }
    profiles::apply_to_run_dir(game_dir, &store, Some(profile), version_id)
}
