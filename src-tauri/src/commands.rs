//! The IPC surface. Every command is a thin wrapper around the launcher core:
//! the web view asks, Rust decides and does the work.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::error::{LauncherError, Result};
use crate::events::log;
use crate::java::{self, JavaInstallation};
use crate::minecraft::assets::AssetIndex;
use crate::minecraft::installer::{self, InstallReport, InstalledVersion};
use crate::minecraft::manifest;
use crate::minecraft::manifest::{ManifestSnapshot, VersionSummary};
use crate::minecraft::launch;
use crate::accounts;
use crate::java_runtime;
use crate::minecraft::version::VersionDetail;
use crate::paths;
use crate::updater;
use crate::proc::command;
use crate::settings::{self, Settings};
use crate::system::{self, SystemInfo};

const MANIFEST_TTL: Duration = Duration::from_secs(600);

pub struct AppState {
    pub client: reqwest::Client,
    pub settings: Mutex<Settings>,
    pub installing: Arc<AtomicBool>,
    pub cancel: Arc<AtomicBool>,
    pub game_running: Arc<AtomicBool>,
    pub game: Arc<Mutex<Option<RunningGame>>>,
    manifest: Mutex<Option<(Instant, ManifestSnapshot)>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            client: crate::net::build_client(),
            settings: Mutex::new(settings::load_or_default()),
            installing: Arc::new(AtomicBool::new(false)),
            cancel: Arc::new(AtomicBool::new(false)),
            game_running: Arc::new(AtomicBool::new(false)),
            game: Arc::new(Mutex::new(None)),
            manifest: Mutex::new(None),
        }
    }

    fn settings_snapshot(&self) -> Settings {
        match self.settings.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    fn cached_manifest(&self) -> Option<ManifestSnapshot> {
        let guard = match self.manifest.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        match guard.as_ref() {
            Some((fetched_at, manifest)) if fetched_at.elapsed() < MANIFEST_TTL => {
                Some(manifest.clone())
            }
            _ => None,
        }
    }

    fn store_manifest(&self, manifest: ManifestSnapshot) {
        let mut guard = match self.manifest.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        *guard = Some((Instant::now(), manifest));
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// One manifest entry as the web view sees it. The manifest calls the type
/// field `type`; over IPC it is `kind`, which the UI filters on.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionEntry {
    pub id: String,
    pub kind: String,
    pub url: String,
    pub time: String,
    pub release_time: String,
    pub sha1: Option<String>,
    pub compliance_level: Option<u32>,
}

impl From<VersionSummary> for VersionEntry {
    fn from(summary: VersionSummary) -> Self {
        Self {
            id: summary.id,
            kind: summary.kind,
            url: summary.url,
            time: summary.time,
            release_time: summary.release_time,
            sha1: summary.sha1,
            compliance_level: summary.compliance_level,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionsResponse {
    pub latest_release: String,
    pub latest_snapshot: String,
    pub versions: Vec<VersionEntry>,
    /// `official`, `mirror` or `cache`.
    pub source: String,
    pub fetched_at: u64,
    pub notice: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub identifier: String,
    pub tauri_version: String,
}

// --------------------------------------------------------------------- settings

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings> {
    Ok(state.settings_snapshot())
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<Settings> {
    let total = system::total_memory_mb();
    let mut next = settings;
    next.sanitize(total);
    if let Ok(dir) = next.game_dir_path() {
        let _ = std::fs::create_dir_all(&dir);
    }
    settings::save(&next)?;
    if let Ok(mut guard) = state.settings.lock() {
        *guard = next.clone();
    }
    Ok(next)
}

#[tauri::command]
pub fn get_system_info() -> Result<SystemInfo> {
    Ok(system::system_info())
}

#[tauri::command]
pub fn get_app_info() -> Result<AppInfo> {
    Ok(AppInfo {
        name: "Voltex Launcher".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        identifier: "app.voltex.launcher".to_string(),
        tauri_version: tauri::VERSION.to_string(),
    })
}

// --------------------------------------------------------------------- versions

#[tauri::command]
pub async fn list_versions(
    state: State<'_, AppState>,
    force_refresh: Option<bool>,
) -> Result<VersionsResponse> {
    if !force_refresh.unwrap_or(false) {
        if let Some(snapshot) = state.cached_manifest() {
            return Ok(versions_response(snapshot));
        }
    }
    let cache_file = paths::config_dir()?.join("manifest_cache.json");
    let snapshot = manifest::load(&state.client, Some(&cache_file)).await?;
    state.store_manifest(snapshot.clone());
    Ok(versions_response(snapshot))
}

fn versions_response(snapshot: ManifestSnapshot) -> VersionsResponse {
    VersionsResponse {
        latest_release: snapshot.manifest.latest.release,
        latest_snapshot: snapshot.manifest.latest.snapshot,
        versions: snapshot
            .manifest
            .versions
            .into_iter()
            .map(VersionEntry::from)
            .collect(),
        source: snapshot.source,
        fetched_at: snapshot.fetched_at,
        notice: snapshot.notice,
    }
}

#[tauri::command]
pub async fn get_version_detail(
    state: State<'_, AppState>,
    version_id: String,
) -> Result<VersionDetail> {
    let settings = state.settings_snapshot();
    let game_dir = settings.game_dir_path()?;
    let version = installer::load_version_json(&state.client, &game_dir, &version_id).await?;

    let (asset_count, asset_size) = cached_asset_stats(&game_dir, &version_id, &version);
    Ok(VersionDetail {
        id: version.id.clone(),
        kind: version.kind.clone(),
        release_time: version.release_time.clone().unwrap_or_default(),
        java_major: version.required_java_major(),
        java_component: version.java_component(),
        main_class: version.main_class.clone().unwrap_or_default(),
        asset_index_id: version
            .asset_index
            .as_ref()
            .map(|index| index.id.clone())
            .unwrap_or_default(),
        library_count: version.libraries.len() as u32,
        client_sha1: version
            .downloads
            .as_ref()
            .and_then(|downloads| downloads.client.as_ref())
            .and_then(|client| client.sha1.clone())
            .unwrap_or_default(),
        client_size: version
            .downloads
            .as_ref()
            .and_then(|downloads| downloads.client.as_ref())
            .and_then(|client| client.size)
            .unwrap_or_default(),
        asset_count,
        asset_size,
    })
}

fn cached_asset_stats(
    game_dir: &std::path::Path,
    version_id: &str,
    version: &crate::minecraft::version::VersionJson,
) -> (u64, u64) {
    let Some(index_ref) = version.asset_index.as_ref() else {
        return (0, 0);
    };
    let path = game_dir
        .join("assets")
        .join("indexes")
        .join(format!("{}.json", index_ref.id));
    if let Ok(bytes) = std::fs::read(&path) {
        if let Ok(index) = serde_json::from_slice::<AssetIndex>(&bytes) {
            let unique = index.unique_objects().len() as u64;
            return (unique, index.total_size());
        }
    }
    let _ = version_id;
    (0, index_ref.total_size.unwrap_or(0))
}

#[tauri::command]
pub fn get_installed_versions(state: State<'_, AppState>) -> Result<Vec<InstalledVersion>> {
    let settings = state.settings_snapshot();
    let game_dir = settings.game_dir_path()?;
    Ok(installer::list_installed(&game_dir))
}

// ----------------------------------------------------------------------- install

#[tauri::command]
pub async fn install_version(
    app: AppHandle,
    state: State<'_, AppState>,
    version_id: String,
) -> Result<InstallReport> {
    if state.installing.swap(true, Ordering::SeqCst) {
        return Err(LauncherError::Other(
            "An installation is already running".to_string(),
        ));
    }
    let result = run_install(&app, &state, &version_id).await;
    state.installing.store(false, Ordering::SeqCst);
    state.cancel.store(false, Ordering::SeqCst);
    result
}

async fn run_install(app: &AppHandle, state: &State<'_, AppState>, version_id: &str) -> Result<InstallReport> {
    let settings = state.settings_snapshot();
    let game_dir = settings.game_dir_path()?;
    std::fs::create_dir_all(&game_dir).map_err(|err| {
        LauncherError::Other(format!("could not create {}: {err}", game_dir.display()))
    })?;

    state.cancel.store(false, Ordering::SeqCst);
    log(app, "info", format!("Installing Minecraft {version_id} into {}", game_dir.display()));

    let concurrency = settings.download_concurrency as usize;
    let (report, saved_id) = match crate::exclusive::find(version_id) {
        Some(spec) => {
            // Forge's installer runs on Java 8.
            let java = match spec.forge_build {
                Some(_) => Some(resolve_java(app, &state.client, settings.java_path.clone(), 8).await?),
                None => None,
            };
            (
                crate::exclusive::install(
                    app,
                    &state.client,
                    &game_dir,
                    spec,
                    java.as_deref(),
                    concurrency,
                    &state.cancel,
                )
                .await?,
                crate::exclusive::spec_id(spec),
            )
        }
        None => (
            installer::install(installer::InstallRequest {
                client: &state.client,
                app,
                game_dir: game_dir.clone(),
                version_id: version_id.to_string(),
                concurrency,
                cancel: &state.cancel,
                loader_stage: false,
            })
            .await?,
            version_id.to_string(),
        ),
    };

    let mut next = settings;
    next.last_version = Some(saved_id);
    if let Ok(mut guard) = state.settings.lock() {
        *guard = next.clone();
    }
    let _ = settings::save(&next);

    let _ = app;
    Ok(report)
}

#[tauri::command]
pub fn cancel_install(state: State<'_, AppState>) -> Result<bool> {
    state.cancel.store(true, Ordering::SeqCst);
    Ok(true)
}

// -------------------------------------------------------------------------- java

#[tauri::command]
pub async fn detect_java(
    state: State<'_, AppState>,
    required_major: Option<u32>,
) -> Result<Vec<JavaInstallation>> {
    let settings = state.settings_snapshot();
    let required = required_major.unwrap_or(21);
    let custom = settings.java_path.clone();
    let installations = tauri::async_runtime::spawn_blocking(move || {
        java::detect(custom.as_deref(), required)
    })
    .await
    .map_err(|err| LauncherError::Other(format!("java detection failed: {err}")))?;
    Ok(installations)
}

/// Requirement of a game version, resolved without downloading anything if the
/// version json is already cached on disk.
#[tauri::command]
pub async fn get_java_requirement(state: State<'_, AppState>, version_id: String) -> Result<u32> {
    let settings = state.settings_snapshot();
    let game_dir = settings.game_dir_path()?;
    let version = installer::load_version_json(&state.client, &game_dir, &version_id).await?;
    Ok(version.required_java_major())
}

// ------------------------------------------------------------------- accounts

#[tauri::command]
pub fn list_accounts() -> Result<accounts::AccountStore> {
    Ok(accounts::load())
}

#[tauri::command]
pub fn add_account(name: String) -> Result<accounts::AccountStore> {
    let mut store = accounts::load();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    accounts::add(&mut store, &name, now)?;
    accounts::save(&store)?;
    Ok(store)
}

#[tauri::command]
pub fn set_active_account(id: String) -> Result<accounts::AccountStore> {
    let mut store = accounts::load();
    accounts::set_active(&mut store, &id)?;
    accounts::save(&store)?;
    Ok(store)
}

#[tauri::command]
pub fn remove_account(id: String) -> Result<accounts::AccountStore> {
    let mut store = accounts::load();
    accounts::remove(&mut store, &id)?;
    accounts::save(&store)?;
    Ok(store)
}

// ---------------------------------------------------------------------- launch

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameState {
    pub running: bool,
    pub exit_code: Option<i32>,
    pub version_id: String,
    /// Unix seconds when the current session started (only while running).
    pub started_at: Option<u64>,
}

pub const EVENT_GAME: &str = "voltex://game";

/// A game process the launcher started and is waiting for.
pub struct RunningGame {
    child: std::process::Child,
    version_id: String,
    started_at: u64,
    started: Instant,
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn emit_game_state(app: &AppHandle, state: GameState) {
    use tauri::Emitter;
    let _ = app.emit(EVENT_GAME, state);
}

/// Finds a java for `major`: a managed runtime, then a system install that
/// satisfies the version, then a fresh download.
async fn resolve_java(
    app: &AppHandle,
    client: &reqwest::Client,
    custom: Option<String>,
    major: u32,
) -> Result<std::path::PathBuf> {
    if let Some(path) = java_runtime::find_managed(major) {
        return Ok(path);
    }
    let found = tauri::async_runtime::spawn_blocking(move || java::detect(custom.as_deref(), major))
        .await
        .map_err(|err| LauncherError::Other(format!("java detection failed: {err}")))?;
    if let Some(install) = found.into_iter().find(|install| install.meets_requirement) {
        return Ok(std::path::PathBuf::from(install.path));
    }
    log(app, "info", format!("No Java {major}+ found on this PC, downloading one"));
    java_runtime::download(app, client, major).await
}

#[tauri::command]
pub async fn launch_game(
    app: AppHandle,
    state: State<'_, AppState>,
    version_id: String,
) -> Result<()> {
    if state.game_running.swap(true, Ordering::SeqCst) {
        return Err(LauncherError::Other("the game is already running".into()));
    }
    let outcome = start_game(&app, &state, &version_id).await;
    if outcome.is_err() {
        state.game_running.store(false, Ordering::SeqCst);
    }
    outcome
}

#[tauri::command]
pub fn stop_game(state: State<'_, AppState>) -> Result<()> {
    let mut guard = lock(&state.game);
    match guard.as_mut() {
        Some(running) => running
            .child
            .kill()
            .map_err(|err| LauncherError::Other(format!("could not stop the game: {err}"))),
        None => Err(LauncherError::Other("the game is not running".into())),
    }
}

#[tauri::command]
pub fn get_playtime() -> Result<crate::playtime::PlaytimeMap> {
    Ok(crate::playtime::load())
}

async fn start_game(app: &AppHandle, state: &State<'_, AppState>, version_id: &str) -> Result<()> {
    let settings = state.settings_snapshot();
    let game_dir = settings.game_dir_path()?;
    let run_dir = match crate::exclusive::find(version_id) {
        Some(spec) => {
            if !launch::client_jar_path(&game_dir, version_id).is_file() {
                return Err(LauncherError::NotFound(format!(
                    "{version_id} is not installed yet — download it in Versions first"
                )));
            }
            crate::exclusive::prepare_instance(app, &state.client, &game_dir, spec).await?
        }
        None => game_dir.clone(),
    };
    if let Err(err) = crate::mods::apply_active_profile(&game_dir, version_id) {
        log(app, "warn", format!("Could not copy profile mods: {err}"));
    }
    if !launch::client_jar_path(&game_dir, version_id).is_file() {
        return Err(LauncherError::NotFound(format!(
            "{version_id} is not installed yet — download it in Versions first"
        )));
    }
    let version = installer::load_version_json(&state.client, &game_dir, version_id).await?;
    let major = version.required_java_major();
    let java = resolve_java(app, &state.client, settings.java_path.clone(), major).await?;
    let account = accounts::load()
        .active()
        .cloned()
        .ok_or_else(|| LauncherError::Other("add an account in the Accounts section first".into()))?;

    let context = crate::minecraft::version::RuleContext::current();
    let argv = launch::build_arguments(
        &version,
        &context,
        &launch::LaunchOptions {
            game_dir: &game_dir,
            run_dir: &run_dir,
            player_name: &account.name,
            ram_min_mb: settings.ram_min_mb,
            ram_max_mb: settings.ram_max_mb,
            extra_jvm_args: &settings.jvm_args,
        },
    )?;

    std::fs::create_dir_all(&run_dir).ok();
    log(
        app,
        "info",
        format!("Starting Minecraft {version_id} as {} with {}", account.name, java.display()),
    );
    let mut child = crate::proc::command(&java)
        .args(&argv)
        .current_dir(&run_dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|err| LauncherError::Other(format!("could not start java: {err}")))?;

    let started_at = now_secs();
    if let Some(stdout) = child.stdout.take() {
        forward_output(app.clone(), stdout, "info");
    }
    if let Some(stderr) = child.stderr.take() {
        forward_output(app.clone(), stderr, "warn");
    }
    *lock(&state.game) = Some(RunningGame {
        child,
        version_id: version_id.to_string(),
        started_at,
        started: Instant::now(),
    });
    emit_game_state(
        app,
        GameState {
            running: true,
            exit_code: None,
            version_id: version_id.to_string(),
            started_at: Some(started_at),
        },
    );
    spawn_waiter(app.clone(), state.game.clone(), state.game_running.clone());

    // What happens to the launcher window once the game is up.
    use tauri::Manager;
    match settings.on_play.as_str() {
        "minimize" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.minimize();
            }
        }
        "close" => app.exit(0),
        _ => {}
    }
    Ok(())
}

/// Watches the running game: records play time and reports the exit code.
fn spawn_waiter(
    app: AppHandle,
    game: Arc<Mutex<Option<RunningGame>>>,
    running: Arc<AtomicBool>,
) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(500));
        let exit_code = {
            let mut guard = lock(&game);
            let Some(process) = guard.as_mut() else { return };
            match process.child.try_wait() {
                Ok(None) => continue,
                Ok(Some(status)) => status.code(),
                Err(_) => None,
            }
        };
        let finished = lock(&game).take();
        running.store(false, Ordering::SeqCst);
        if let Some(process) = finished {
            let seconds = process.started.elapsed().as_secs();
            if let Err(err) = crate::playtime::record(&process.version_id, seconds, now_secs()) {
                log(&app, "warn", format!("could not save play time: {err}"));
            }
            log(
                &app,
                if exit_code == Some(0) { "success" } else { "warn" },
                format!(
                    "Minecraft exited (code {}) after {} min",
                    exit_code.map(|c| c.to_string()).unwrap_or_else(|| "?".into()),
                    seconds / 60
                ),
            );
            emit_game_state(
                &app,
                GameState {
                    running: false,
                    exit_code,
                    version_id: process.version_id.clone(),
                    started_at: None,
                },
            );
        }
        return;
    });
}

fn forward_output(app: AppHandle, stream: impl std::io::Read + Send + 'static, level: &'static str) {
    std::thread::spawn(move || {
        use std::io::BufRead;
        let reader = std::io::BufReader::new(stream);
        for line in reader.lines().map_while(std::result::Result::ok) {
            log(&app, level, line);
        }
    });
}

// ------------------------------------------------------------------------- shell

#[tauri::command]
pub fn open_game_dir(state: State<'_, AppState>) -> Result<String> {
    let settings = state.settings_snapshot();
    let game_dir = settings.game_dir_path()?;
    std::fs::create_dir_all(&game_dir).ok();
    open_in_file_manager(&game_dir)?;
    Ok(game_dir.to_string_lossy().to_string())
}

#[tauri::command]
pub fn open_config_dir() -> Result<String> {
    let dir = paths::config_dir()?;
    std::fs::create_dir_all(&dir).ok();
    open_in_file_manager(&dir)?;
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn check_for_update(state: State<'_, AppState>) -> Result<updater::UpdateInfo> {
    updater::check(&state.client).await
}

#[tauri::command]
pub async fn install_update(app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    updater::install(app, &state.client).await
}

#[tauri::command]
pub fn open_release_page() -> Result<()> {
    open_in_file_manager(std::path::Path::new(updater::RELEASES_PAGE))
}

fn open_in_file_manager(path: &std::path::Path) -> Result<()> {
    #[cfg(windows)]
    let program = "explorer";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(all(unix, not(target_os = "macos")))]
    let program = "xdg-open";

    command(program)
        .arg(path)
        .spawn()
        .map_err(|err| LauncherError::Other(format!("could not open {path:?}: {err}")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_entries_use_kind_key() {
        let entry = VersionEntry {
            id: "1.8".into(),
            kind: "release".into(),
            url: String::new(),
            time: String::new(),
            release_time: String::new(),
            sha1: None,
            compliance_level: None,
        };
        let value = serde_json::to_value(&entry).unwrap();
        assert_eq!(value["kind"], "release");
        assert!(value.get("type").is_none());
        assert!(value.get("releaseTime").is_some());
    }
}
