//! Where Voltex keeps its data.

use std::path::PathBuf;

use crate::error::{LauncherError, Result};

/// `%APPDATA%\Voltex` on Windows, `~/.config/Voltex` on Linux, ...
pub fn config_dir() -> Result<PathBuf> {
    let base = dirs::config_dir()
        .or_else(dirs::data_dir)
        .ok_or_else(|| LauncherError::Other("could not resolve the config directory".into()))?;
    Ok(base.join("Voltex"))
}

pub fn settings_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("settings.json"))
}

/// `%APPDATA%\Voltex` data folder for downloaded runtimes (kept out of config).
pub fn data_dir() -> Result<PathBuf> {
    let base = dirs::data_dir()
        .ok_or_else(|| LauncherError::Other("could not resolve the data directory".into()))?;
    Ok(base.join("Voltex"))
}

/// Default game directory: `%APPDATA%\Voltex\minecraft` / `~/.local/share/Voltex/minecraft`.
pub fn default_game_dir() -> Result<PathBuf> {
    let base = dirs::data_dir()
        .ok_or_else(|| LauncherError::Other("could not resolve the data directory".into()))?;
    Ok(base.join("Voltex").join("minecraft"))
}
