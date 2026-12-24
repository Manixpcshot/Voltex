//! Curated "Exclusive" builds: a vanilla base, the Fabric loader, Fabric API
//! and the Voltex mod. The mod ships inside the launcher, so every launcher
//! update also updates it. This module only describes the builds for now;
//! the install pipeline comes in a later step.

use serde::Serialize;

use crate::error::Result;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExclusiveVersion {
    /// Id shown in the launcher, also used as the install folder name.
    pub id: String,
    /// Vanilla Minecraft version the build is based on.
    pub base_version: String,
    pub loader: String,
    pub loader_label: String,
    /// Mods that come with the build.
    pub mods: Vec<String>,
    /// `planned` until the install pipeline is available.
    pub status: String,
}

fn build(base: &str, loader: &str, loader_label: &str) -> ExclusiveVersion {
    ExclusiveVersion {
        id: format!("voltex-{loader}-{base}"),
        base_version: base.to_string(),
        loader: loader.to_string(),
        loader_label: loader_label.to_string(),
        mods: vec![
            "Fabric API".to_string(),
            "Voltex HUD (FPS · CPS · WASD · Right Shift)".to_string(),
        ],
        status: "planned".to_string(),
    }
}

pub fn curated() -> Vec<ExclusiveVersion> {
    vec![
        build("1.21.4", "fabric", "Fabric"),
        build("1.20.1", "fabric", "Fabric"),
    ]
}

#[tauri::command]
pub fn list_exclusive_versions() -> Result<Vec<ExclusiveVersion>> {
    Ok(curated())
}
