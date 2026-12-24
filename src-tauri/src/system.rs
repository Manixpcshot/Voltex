//! Machine information used to bound the RAM slider.

use serde::Serialize;
use sysinfo::System;

use crate::paths;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub total_memory_mb: u64,
    pub available_memory_mb: u64,
    pub cpu_count: usize,
    pub os: String,
    pub arch: String,
    pub app_version: String,
    pub config_dir: String,
    pub default_game_dir: String,
}

pub fn total_memory_mb() -> u64 {
    let mut system = System::new();
    system.refresh_memory();
    (system.total_memory() / 1_048_576).max(1024)
}

pub fn system_info() -> SystemInfo {
    let mut system = System::new();
    system.refresh_memory();
    SystemInfo {
        total_memory_mb: (system.total_memory() / 1_048_576).max(1024),
        available_memory_mb: system.available_memory() / 1_048_576,
        cpu_count: System::physical_core_count().unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|value| value.get())
                .unwrap_or(1)
        }),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        config_dir: paths::config_dir()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_default(),
        default_game_dir: paths::default_game_dir()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_default(),
    }
}
