//! Parsing of a version json document (`versions/<id>/<id>.json`), including
//! the rule system that decides which libraries belong to the current platform.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionJson {
    pub id: String,
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub main_class: Option<String>,
    #[serde(default)]
    pub assets: Option<String>,
    #[serde(default)]
    pub asset_index: Option<AssetIndexRef>,
    #[serde(default)]
    pub downloads: Option<VersionDownloads>,
    #[serde(default)]
    pub libraries: Vec<Library>,
    #[serde(default)]
    pub java_version: Option<JavaVersion>,
    #[serde(default)]
    pub release_time: Option<String>,
    #[serde(default)]
    pub time: Option<String>,
    #[serde(default)]
    pub minimum_launcher_version: Option<u32>,
    #[serde(default)]
    pub inherits_from: Option<String>,
    #[serde(default)]
    pub arguments: Option<serde_json::Value>,
    /// Pre-1.13 argument string, e.g. `--username ${auth_player_name} ...`.
    #[serde(default)]
    pub minecraft_arguments: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaVersion {
    #[serde(default)]
    pub component: Option<String>,
    pub major_version: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetIndexRef {
    pub id: String,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default)]
    pub total_size: Option<u64>,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VersionDownloads {
    #[serde(default)]
    pub client: Option<Artifact>,
    #[serde(default)]
    pub server: Option<Artifact>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artifact {
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Library {
    pub name: String,
    #[serde(default)]
    pub downloads: Option<LibraryDownloads>,
    #[serde(default)]
    pub natives: Option<HashMap<String, String>>,
    #[serde(default)]
    pub rules: Option<Vec<Rule>>,
    #[serde(default)]
    pub extract: Option<Extract>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LibraryDownloads {
    #[serde(default)]
    pub artifact: Option<Artifact>,
    #[serde(default)]
    pub classifiers: Option<HashMap<String, Artifact>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Extract {
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rule {
    pub action: String,
    #[serde(default)]
    pub os: Option<OsRule>,
    #[serde(default)]
    pub features: Option<HashMap<String, bool>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OsRule {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub arch: Option<String>,
}

/// Platform facts used when evaluating library rules.
#[derive(Debug, Clone)]
pub struct RuleContext {
    /// Mojang naming: windows / osx / linux.
    pub os_name: String,
    pub os_version: String,
    pub arch: String,
    pub features: HashMap<String, bool>,
}

impl RuleContext {
    pub fn current() -> Self {
        let os_name = match std::env::consts::OS {
            "windows" => "windows",
            "macos" => "osx",
            other => other,
        }
        .to_string();
        let arch = match std::env::consts::ARCH {
            "x86_64" | "amd64" => "x86_64",
            "x86" | "i686" => "x86",
            "aarch64" | "arm64" => "arm64",
            other => other,
        }
        .to_string();
        let mut features = HashMap::new();
        features.insert("is_demo_user".to_string(), false);
        features.insert("has_custom_resolution".to_string(), false);
        features.insert("has_quick_plays_support".to_string(), false);
        features.insert("is_quick_play_singleplayer".to_string(), false);
        features.insert("is_quick_play_multiplayer".to_string(), false);
        features.insert("is_quick_play_realms".to_string(), false);
        Self {
            os_name,
            os_version: String::new(),
            arch,
            features,
        }
    }
}

/// Mojang rule evaluation: no rules means "allowed"; otherwise everything is
/// denied until a matching `allow` rule is found.
pub fn rules_allow(rules: &Option<Vec<Rule>>, ctx: &RuleContext) -> bool {
    let rules = match rules {
        Some(rules) if !rules.is_empty() => rules,
        _ => return true,
    };
    let mut allowed = false;
    for rule in rules {
        if rule_matches(rule, ctx) {
            allowed = rule.action == "allow";
        }
    }
    allowed
}

fn rule_matches(rule: &Rule, ctx: &RuleContext) -> bool {
    if let Some(os) = &rule.os {
        if let Some(name) = &os.name {
            if !name.eq_ignore_ascii_case(&ctx.os_name) {
                return false;
            }
        }
        if let Some(arch) = &os.arch {
            if !arch.eq_ignore_ascii_case(&ctx.arch) {
                return false;
            }
        }
        if let Some(version) = &os.version {
            // OS version rules are regexes upstream; a prefix check covers the
            // handful of versions that use them.
            if !version.is_empty() && !ctx.os_version.starts_with(version.trim_start_matches('^')) {
                return false;
            }
        }
    }
    if let Some(features) = &rule.features {
        for (key, expected) in features {
            let actual = ctx.features.get(key).copied().unwrap_or(false);
            if actual != *expected {
                return false;
            }
        }
    }
    true
}

impl Library {
    /// Classifier key for natives on the current platform, e.g.
    /// `natives-windows-64`.
    pub fn native_classifier(&self, ctx: &RuleContext) -> Option<String> {
        let natives = self.natives.as_ref()?;
        let template = natives.get(&ctx.os_name)?;
        Some(template.replace("${arch}", arch_bits(&ctx.arch)))
    }

    pub fn artifact(&self) -> Option<&Artifact> {
        self.downloads.as_ref().and_then(|d| d.artifact.as_ref())
    }

    pub fn classifier(&self, key: &str) -> Option<&Artifact> {
        self.downloads
            .as_ref()
            .and_then(|d| d.classifiers.as_ref())
            .and_then(|classifiers| classifiers.get(key))
    }

    /// Maven coordinate path, e.g. `net/java/jinput/jinput/2.0.1/jinput-2.0.1.jar`.
    /// Old versions ship libraries without a `downloads` block, so the path has
    /// to be derived from the coordinates.
    pub fn maven_path(&self) -> String {
        if let Some(path) = self.artifact().and_then(|artifact| artifact.path.clone()) {
            return path;
        }
        maven_path_from_name(&self.name)
    }
}

pub fn arch_bits(arch: &str) -> &'static str {
    match arch {
        "x86_64" => "64",
        "x86" => "32",
        _ => "64",
    }
}

pub fn maven_path_from_name(name: &str) -> String {
    let mut parts = name.split(':');
    let group = parts.next().unwrap_or_default().replace('.', "/");
    let artifact = parts.next().unwrap_or_default();
    let version = parts.next().unwrap_or_default();
    let classifier = parts.next();
    let file = match classifier {
        Some(classifier) => format!("{artifact}-{version}-{classifier}.jar"),
        None => format!("{artifact}-{version}.jar"),
    };
    format!("{group}/{artifact}/{version}/{file}")
}

impl VersionJson {
    /// The Java major version this game version needs.
    pub fn required_java_major(&self) -> u32 {
        if let Some(java) = &self.java_version {
            return java.major_version;
        }
        fallback_java_major(self.release_time.as_deref(), &self.id)
    }

    pub fn java_component(&self) -> String {
        match &self.java_version {
            Some(java) => java.component.clone().unwrap_or_else(|| "jre-legacy".to_string()),
            None => "jre-legacy".to_string(),
        }
    }
}

/// Versions released before `javaVersion` was added to the json still have a
/// well known requirement: 1.17 needs 16, everything newer needs 17+, anything
/// older runs on Java 8.
fn fallback_java_major(release_time: Option<&str>, id: &str) -> u32 {
    if let Some(time) = release_time {
        // e.g. "2021-06-08T11:11:20+00:00"
        if time >= "2024-06-13" {
            return 21;
        }
        if time >= "2021-11-30" {
            return 17;
        }
        if time >= "2021-06-08" {
            return 16;
        }
        return 8;
    }
    let trimmed = id.trim_start_matches("1.");
    if let Ok(minor) = trimmed.split('.').next().unwrap_or("0").parse::<u32>() {
        if id.starts_with("1.") && minor < 17 {
            return 8;
        }
        if minor == 17 {
            return 16;
        }
        if minor >= 18 {
            return 17;
        }
    }
    8
}

/// Numbers shown in the UI for a version card.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionDetail {
    pub id: String,
    pub kind: String,
    pub release_time: String,
    pub java_major: u32,
    pub java_component: String,
    pub main_class: String,
    pub asset_index_id: String,
    pub library_count: u32,
    pub client_sha1: String,
    pub client_size: u64,
    pub asset_count: u64,
    pub asset_size: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maven_path_without_classifier() {
        assert_eq!(
            maven_path_from_name("net.java.jinput:jinput:2.0.1"),
            "net/java/jinput/jinput/2.0.1/jinput-2.0.1.jar"
        );
    }

    #[test]
    fn maven_path_with_classifier() {
        assert_eq!(
            maven_path_from_name("org.lwjgl:lwjgl:3.3.1:natives-windows"),
            "org/lwjgl/lwjgl/3.3.1/lwjgl-3.3.1-natives-windows.jar"
        );
    }

    #[test]
    fn java_fallback_by_release_time() {
        assert_eq!(fallback_java_major(Some("2024-06-13"), "1.21"), 21);
        assert_eq!(fallback_java_major(Some("2020-01-01"), "1.15.2"), 8);
    }
}
