//! The official Mojang version manifest (`version_manifest_v2.json`).

use serde::{Deserialize, Serialize};

pub const VERSION_MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
pub const ASSET_OBJECT_BASE: &str = "https://resources.download.minecraft.net";
pub const MAVEN_BASE: &str = "https://libraries.minecraft.net";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VersionManifest {
    pub latest: LatestVersions,
    pub versions: Vec<VersionSummary>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LatestVersions {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VersionSummary {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    #[serde(default)]
    pub time: String,
    #[serde(rename = "releaseTime", default)]
    pub release_time: String,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(rename = "complianceLevel", default)]
    pub compliance_level: Option<u32>,
}

impl VersionSummary {
    pub fn is_release(&self) -> bool {
        self.kind == "release"
    }

    /// `old_beta` / `old_alpha` versions are listed but not installable by
    /// phase 1 of the launcher.
    pub fn is_legacy(&self) -> bool {
        self.kind.starts_with("old_")
    }
}

impl VersionManifest {
    pub fn find(&self, id: &str) -> Option<&VersionSummary> {
        self.versions.iter().find(|version| version.id == id)
    }
}
