//! Builds the java command line for an installed version.
//!
//! Everything here is pure data work: classpath, natives, argument rules and
//! placeholder substitution. Starting the process happens in `commands.rs`.
//! Only offline (player name) sessions are supported for now.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::error::{LauncherError, Result};
use crate::minecraft::version::{rules_allow, Rule, RuleContext, VersionJson};

pub const LAUNCHER_NAME: &str = "Voltex Launcher";

pub fn client_jar_path(game_dir: &Path, version_id: &str) -> PathBuf {
    game_dir
        .join("versions")
        .join(version_id)
        .join(format!("{version_id}.jar"))
}

pub fn natives_dir(game_dir: &Path, version_id: &str) -> PathBuf {
    game_dir.join("natives").join(version_id)
}

pub struct LaunchOptions<'a> {
    /// Shared game folder: libraries, assets, natives and versions.
    pub game_dir: &'a Path,
    /// Folder the game runs from (`game_directory`). Exclusive builds use
    /// their own instance folder here so their mods stay separate.
    pub run_dir: &'a Path,
    pub player_name: &'a str,
    pub ram_min_mb: u32,
    pub ram_max_mb: u32,
    /// Extra JVM flags from the settings, split on whitespace.
    pub extra_jvm_args: &'a str,
}

/// Offline-mode UUID, the same way vanilla derives it: MD5 of
/// `OfflinePlayer:<name>` with the version-3 bits set.
pub fn offline_uuid(name: &str) -> String {
    let mut bytes = md5::compute(format!("OfflinePlayer:{name}").as_bytes()).0;
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// Library jars for the current platform plus the client jar, in order.
pub fn build_classpath(version: &VersionJson, game_dir: &Path, ctx: &RuleContext) -> Vec<PathBuf> {
    let libraries_dir = game_dir.join("libraries");
    let mut seen: HashSet<String> = HashSet::new();
    let mut entries: Vec<PathBuf> = Vec::new();
    for library in &version.libraries {
        if !rules_allow(&library.rules, ctx) {
            continue;
        }
        // Native classifier jars are extracted, not put on the classpath.
        if library.artifact().is_none() {
            continue;
        }
        let relative = library.maven_path();
        if seen.insert(relative.clone()) {
            entries.push(libraries_dir.join(relative));
        }
    }
    entries.push(client_jar_path(game_dir, &version.id));
    entries
}

/// Evaluates a Mojang `arguments` list: plain strings and `{rules, value}` objects.
fn collect_arguments(list: &[Value], ctx: &RuleContext) -> Vec<String> {
    let mut out = Vec::new();
    for item in list {
        match item {
            Value::String(text) => out.push(text.clone()),
            Value::Object(object) => {
                let rules: Option<Vec<Rule>> = object
                    .get("rules")
                    .and_then(|value| serde_json::from_value(value.clone()).ok());
                if !rules_allow(&rules, ctx) {
                    continue;
                }
                match object.get("value") {
                    Some(Value::String(text)) => out.push(text.clone()),
                    Some(Value::Array(values)) => out.extend(
                        values
                            .iter()
                            .filter_map(|value| value.as_str().map(str::to_string)),
                    ),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    out
}

/// Full argv for the JVM, starting with the JVM flags and ending with the main
/// class and game arguments (the java executable itself is not included).
pub fn build_arguments(
    version: &VersionJson,
    ctx: &RuleContext,
    options: &LaunchOptions<'_>,
) -> Result<Vec<String>> {
    let main_class = version
        .main_class
        .clone()
        .ok_or_else(|| LauncherError::Other(format!("{} has no main class", version.id)))?;

    let game_dir = options.game_dir;
    let natives = natives_dir(game_dir, &version.id);
    let separator = if cfg!(windows) { ";" } else { ":" };
    let classpath_parts = build_classpath(version, game_dir, ctx);
    let classpath = classpath_parts
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join(separator);

    let asset_index = version
        .asset_index
        .as_ref()
        .map(|index| index.id.clone())
        .or_else(|| version.assets.clone())
        .unwrap_or_else(|| "legacy".to_string());
    let uuid = offline_uuid(options.player_name);
    let variables: HashMap<&str, String> = HashMap::from([
        ("auth_player_name", options.player_name.to_string()),
        ("version_name", version.id.clone()),
        ("game_directory", options.run_dir.to_string_lossy().to_string()),
        ("assets_root", game_dir.join("assets").to_string_lossy().to_string()),
        ("assets_index_name", asset_index),
        ("auth_uuid", uuid),
        ("auth_access_token", "0".to_string()),
        ("auth_xuid", "0".to_string()),
        ("clientid", "0".to_string()),
        ("user_type", "legacy".to_string()),
        ("user_properties", "{}".to_string()),
        ("version_type", version.kind.clone()),
        ("natives_directory", natives.to_string_lossy().to_string()),
        ("launcher_name", LAUNCHER_NAME.to_string()),
        ("launcher_version", env!("CARGO_PKG_VERSION").to_string()),
        ("classpath", classpath.clone()),
        ("classpath_separator", separator.to_string()),
        (
            "library_directory",
            game_dir.join("libraries").to_string_lossy().to_string(),
        ),
    ]);
    let substitute = |text: &str| -> String {
        let mut out = text.to_string();
        for (key, value) in &variables {
            out = out.replace(&format!("${{{key}}}"), value);
        }
        out
    };

    let mut jvm: Vec<String> = vec![
        format!("-Xms{}M", options.ram_min_mb),
        format!("-Xmx{}M", options.ram_max_mb),
    ];
    jvm.extend(options.extra_jvm_args.split_whitespace().map(str::to_string));

    let mut game: Vec<String> = Vec::new();
    let modern = version.arguments.as_ref();
    match modern {
        Some(arguments) => {
            match arguments.get("jvm").and_then(Value::as_array) {
                Some(list) => jvm.extend(
                    collect_arguments(list, ctx)
                        .iter()
                        .map(|arg| substitute(arg)),
                ),
                None => jvm.extend(default_jvm(&substitute)),
            }
            if let Some(list) = arguments.get("game").and_then(Value::as_array) {
                game.extend(collect_arguments(list, ctx).iter().map(|arg| substitute(arg)));
            }
        }
        None => {
            // Versions before 1.13 use one `minecraftArguments` string.
            jvm.extend(default_jvm(&substitute));
            if let Some(legacy) = &version.minecraft_arguments {
                game.extend(legacy.split_whitespace().map(|arg| substitute(arg)));
            }
        }
    }

    let mut argv = jvm;
    argv.push(main_class);
    argv.extend(game);
    Ok(argv)
}

fn default_jvm(substitute: &impl Fn(&str) -> String) -> Vec<String> {
    vec![
        substitute("-Djava.library.path=${natives_directory}"),
        substitute("-Dminecraft.launcher.brand=${launcher_name}"),
        substitute("-Dminecraft.launcher.version=${launcher_version}"),
        "-cp".to_string(),
        substitute("${classpath}"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_uuid_matches_vanilla() {
        assert_eq!(offline_uuid("Notch"), "b50ad385-829d-3141-a216-7e7d7539ba7f");
    }
}
