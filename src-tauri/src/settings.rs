//! Launcher settings, persisted as json in the user config directory.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{LauncherError, Result};
use crate::paths;

/// Theme ids the launcher knows; anything else falls back to `violet`.
pub const THEMES: [&str; 6] = ["violet", "light", "amber", "pink", "emerald", "ocean"];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// `en` (default) or `fa`.
    pub language: String,
    pub ram_min_mb: u32,
    pub ram_max_mb: u32,
    /// Manual java executable override, e.g. `C:\Program Files\Java\jdk-21\bin\java.exe`.
    pub java_path: Option<String>,
    pub game_dir: String,
    pub download_concurrency: u32,
    pub jvm_args: String,
    pub last_version: Option<String>,
    pub show_snapshots: bool,
    pub close_launcher_on_start: bool,
    /// Offline player name (3-16 letters, digits or `_`).
    pub player_name: String,
    /// What the launcher does when the game starts: `minimize`, `close` or `stay`.
    pub on_play: String,
    /// Colour theme id, see `THEMES` in the UI.
    pub theme: String,
    /// Your own CurseForge API key (console.curseforge.com). Empty = CurseForge off.
    pub curseforge_api_key: String,
    /// UI rendering: `full` (glass, shadows, animations) or `lite` (flat, faster on weak GPUs).
    pub ui_performance: String,
    /// Eased, pixel-based scrolling for long pages.
    pub smooth_scroll: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            ram_min_mb: 512,
            ram_max_mb: 4096,
            java_path: None,
            game_dir: String::new(),
            download_concurrency: 12,
            jvm_args: String::new(),
            last_version: None,
            show_snapshots: false,
            close_launcher_on_start: false,
            player_name: "Player".to_string(),
            on_play: "minimize".to_string(),
            theme: "violet".to_string(),
            curseforge_api_key: String::new(),
            ui_performance: "full".to_string(),
            smooth_scroll: true,
        }
    }
}

impl Settings {
    pub fn game_dir_path(&self) -> Result<PathBuf> {
        if self.game_dir.trim().is_empty() {
            paths::default_game_dir()
        } else {
            Ok(PathBuf::from(self.game_dir.trim()))
        }
    }

    /// Clamps ram values into something the JVM accepts and that fits the
    /// machine, then fills in defaults for empty fields.
    pub fn sanitize(&mut self, total_memory_mb: u64) {
        let total = total_memory_mb.max(1024) as u32;
        if self.game_dir.trim().is_empty() {
            self.game_dir = paths::default_game_dir()
                .map(|path| path.to_string_lossy().to_string())
                .unwrap_or_default();
        }
        self.ram_min_mb = self.ram_min_mb.clamp(256, total.saturating_sub(512).max(512));
        let max_allowed = (total.saturating_sub(512)).max(512);
        self.ram_max_mb = self.ram_max_mb.clamp(1024.min(max_allowed), max_allowed);
        if self.ram_min_mb > self.ram_max_mb {
            self.ram_min_mb = self.ram_max_mb;
        }
        self.download_concurrency = self.download_concurrency.clamp(1, 32);
        let name: String = self
            .player_name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .take(16)
            .collect();
        self.player_name = if name.is_empty() { "Player".to_string() } else { name };
        if !matches!(self.on_play.as_str(), "minimize" | "close" | "stay") {
            self.on_play = "minimize".to_string();
        }
        self.curseforge_api_key = self.curseforge_api_key.trim().to_string();
        if !THEMES.contains(&self.theme.as_str()) {
            self.theme = "violet".to_string();
        }
        if !matches!(self.ui_performance.as_str(), "full" | "lite") {
            self.ui_performance = "full".to_string();
        }
        if self.language != "en" && self.language != "fa" {
            self.language = "en".to_string();
        }
        if self.java_path.as_ref().is_some_and(|path| path.trim().is_empty()) {
            self.java_path = None;
        }
    }
}

pub fn load_or_default() -> Settings {
    let mut settings = Settings::default();
    if let Ok(path) = paths::settings_file() {
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str::<Settings>(&raw) {
                settings = parsed;
            }
        }
    }
    if settings.game_dir.trim().is_empty() {
        if let Ok(dir) = paths::default_game_dir() {
            settings.game_dir = dir.to_string_lossy().to_string();
        }
    }
    settings
}

pub fn save(settings: &Settings) -> Result<()> {
    let path = paths::settings_file()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| {
            LauncherError::Other(format!("could not create {parent:?}: {err}"))
        })?;
    }
    let json = serde_json::to_string_pretty(settings)?;
    std::fs::write(&path, json)
        .map_err(|err| LauncherError::Other(format!("could not write {path:?}: {err}")))?;
    Ok(())
}
