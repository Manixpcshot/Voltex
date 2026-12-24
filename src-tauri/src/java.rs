//! Java discovery and version parsing.
//!
//! Voltex looks for a JVM in the usual places (JAVA_HOME, PATH, vendor
//! directories, the official launcher runtime) and reports which one actually
//! satisfies the requirement of the selected game version.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::proc::command;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaInstallation {
    pub path: String,
    /// Full version string reported by `java -version`, e.g. `17.0.8`.
    pub version: String,
    pub major: u32,
    pub vendor: String,
    pub architecture: String,
    pub is_64_bit: bool,
    /// Where the path came from (`environment`, `path`, `vendor`, `minecraft`,
    /// `custom`).
    pub source: String,
    /// True when this JVM can run the selected game version.
    pub meets_requirement: bool,
}

pub fn java_binary_name() -> &'static str {
    if cfg!(windows) {
        "java.exe"
    } else {
        "java"
    }
}

/// Scans the machine for JVMs. Blocking: spawns `java -version` for each
/// candidate, so call it from a blocking context.
pub fn detect(custom_path: Option<&str>, required_major: u32) -> Vec<JavaInstallation> {
    let mut candidates: Vec<(PathBuf, &'static str)> = Vec::new();

    if let Some(custom) = custom_path {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            let path = PathBuf::from(trimmed);
            let binary = if path.is_dir() {
                path.join("bin").join(java_binary_name())
            } else {
                path
            };
            if binary.is_file() {
                candidates.push((binary, "custom"));
            }
        }
    }

    for variable in ["JAVA_HOME", "JDK_HOME"] {
        if let Ok(value) = std::env::var(variable) {
            if !value.trim().is_empty() {
                let binary = PathBuf::from(value).join("bin").join(java_binary_name());
                if binary.is_file() {
                    candidates.push((binary, "environment"));
                }
            }
        }
    }

    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let binary = dir.join(java_binary_name());
            if binary.is_file() {
                candidates.push((binary, "path"));
            }
        }
    }

    for root in vendor_roots() {
        collect_java_binaries(&root, 3, &mut candidates);
    }
    for root in minecraft_runtime_roots() {
        collect_java_binaries(&root, 5, &mut candidates);
    }

    let mut seen: HashSet<String> = HashSet::new();
    let mut installations: Vec<JavaInstallation> = Vec::new();
    for (path, source) in candidates {
        let key = std::fs::canonicalize(&path)
            .unwrap_or_else(|_| path.clone())
            .to_string_lossy()
            .to_ascii_lowercase();
        if !seen.insert(key) {
            continue;
        }
        if let Some(installation) = probe(&path, source, required_major) {
            installations.push(installation);
        }
        if installations.len() >= 32 {
            break;
        }
    }

    installations.sort_by(|a, b| {
        b.meets_requirement
            .cmp(&a.meets_requirement)
            .then(b.major.cmp(&a.major))
            .then(a.path.cmp(&b.path))
    });
    installations
}

fn collect_java_binaries(root: &Path, depth: u32, out: &mut Vec<(PathBuf, &'static str)>) {
    if depth == 0 || !root.is_dir() {
        return;
    }
    let binary = root.join("bin").join(java_binary_name());
    if binary.is_file() {
        out.push((binary, source_for_root(root)));
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.path().is_dir() {
            collect_java_binaries(&entry.path(), depth - 1, out);
        }
    }
}

fn source_for_root(root: &Path) -> &'static str {
    let text = root.to_string_lossy().to_ascii_lowercase();
    if text.contains("minecraft") || text.contains("runtime") {
        "minecraft"
    } else {
        "vendor"
    }
}

fn vendor_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        let vendor_folders = [
            "Java",
            "Eclipse Adoptium",
            "Eclipse Foundation",
            "AdoptOpenJDK",
            "Microsoft",
            "Amazon Corretto",
            "Zulu",
            "BellSoft",
            "Semeru",
            "SapMachine",
            "JetBrains",
            "RedHat",
            "GraalVM",
        ];
        for variable in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Ok(base) = std::env::var(variable) {
                for vendor in vendor_folders {
                    roots.push(PathBuf::from(&base).join(vendor));
                }
                roots.push(PathBuf::from(&base).join("Programs").join("Eclipse Adoptium"));
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        roots.push(PathBuf::from("/Library/Java/JavaVirtualMachines"));
        roots.push(PathBuf::from("/System/Library/Java/JavaVirtualMachines"));
        if let Some(home) = dirs::home_dir() {
            roots.push(home.join("Library/Java/JavaVirtualMachines"));
        }
        roots.push(PathBuf::from("/opt/homebrew/opt"));
        roots.push(PathBuf::from("/usr/local/opt"));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for path in ["/usr/lib/jvm", "/usr/java", "/opt/java", "/opt/jdk", "/opt"] {
            roots.push(PathBuf::from(path));
        }
        if let Some(home) = dirs::home_dir() {
            roots.push(home.join(".sdkman/candidates/java"));
            roots.push(home.join(".jdks"));
        }
    }
    roots
}

fn minecraft_runtime_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(appdata).join(".minecraft").join("runtime"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        roots.push(
            PathBuf::from(&local)
                .join("Packages")
                .join("Microsoft.4297127D64EC6_8wekyb3d8bbwe")
                .join("LocalCache")
                .join("Local")
                .join("runtime"),
        );
    }
    if let Some(home) = dirs::home_dir() {
        roots.push(home.join(".minecraft").join("runtime"));
        roots.push(home.join(".local/share/minecraft").join("runtime"));
        #[cfg(target_os = "macos")]
        roots.push(home.join("Library/Application Support/minecraft/runtime"));
    }
    roots
}

fn probe(binary: &Path, source: &'static str, required_major: u32) -> Option<JavaInstallation> {
    let output = command(binary).arg("-version").output().ok()?;
    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    if text.trim().is_empty() {
        return None;
    }
    let version = extract_version(&text)?;
    let major = extract_major(&version)?;
    Some(JavaInstallation {
        path: binary.to_string_lossy().to_string(),
        version,
        major,
        vendor: extract_vendor(&text),
        architecture: extract_architecture(&text),
        is_64_bit: is_64_bit(&text),
        source: source.to_string(),
        meets_requirement: major >= required_major,
    })
}

/// Extracts `17.0.8` from `openjdk version "17.0.8" 2023-07-18`.
pub fn extract_version(text: &str) -> Option<String> {
    let start = text.find("version \"")? + "version \"".len();
    let rest = &text[start..];
    let end = rest.find('"')?;
    Some(rest[..end].trim().to_string())
}

/// Java 8 reports `1.8.0_392`, everything newer reports `17.0.8`.
pub fn extract_major(version: &str) -> Option<u32> {
    let cleaned = version.trim();
    if let Some(rest) = cleaned.strip_prefix("1.") {
        let major = rest
            .split(|character: char| !character.is_ascii_digit())
            .next()?
            .parse::<u32>()
            .ok()?;
        return Some(major);
    }
    let digits = cleaned
        .split(|character: char| !character.is_ascii_digit())
        .next()?;
    digits.parse::<u32>().ok()
}

fn extract_vendor(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let vendors = [
        ("temurin", "Eclipse Temurin"),
        ("adoptium", "Eclipse Temurin"),
        ("adoptopenjdk", "AdoptOpenJDK"),
        ("graalvm", "GraalVM"),
        ("corretto", "Amazon Corretto"),
        ("zulu", "Azul Zulu"),
        ("liberica", "BellSoft Liberica"),
        ("sapmachine", "SapMachine"),
        ("openj9", "Eclipse OpenJ9"),
        ("microsoft", "Microsoft OpenJDK"),
        ("semeru", "IBM Semeru"),
        ("jetbrains", "JetBrains Runtime"),
        ("openjdk", "OpenJDK"),
        ("java(tm)", "Oracle JDK"),
    ];
    for (needle, name) in vendors {
        if lower.contains(needle) {
            return name.to_string();
        }
    }
    "Unknown".to_string()
}

fn extract_architecture(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    if lower.contains("aarch64") || lower.contains("arm64") {
        "arm64".to_string()
    } else if lower.contains("x86_64") || lower.contains("amd64") {
        "x86_64".to_string()
    } else if lower.contains("x86") || lower.contains("i386") || lower.contains("i686") {
        "x86".to_string()
    } else {
        std::env::consts::ARCH.to_string()
    }
}

fn is_64_bit(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("64-bit") || lower.contains("x86_64") || lower.contains("amd64") || lower.contains("aarch64")
}

/// Human readable summary used by the settings screen.
pub fn best_summary(installs: &[JavaInstallation], required_major: u32) -> String {
    match installs.first() {
        Some(installation) if installation.meets_requirement => format!(
            "Java {} ({})",
            installation.major, installation.vendor
        ),
        Some(installation) => format!(
            "Java {} found, but Java {} or newer is required",
            installation.major, required_major
        ),
        None => format!("No Java runtime found (Java {required_major} required)"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modern_version() {
        let version = extract_version("openjdk version \"17.0.8\" 2023-07-18").unwrap();
        assert_eq!(version, "17.0.8");
        assert_eq!(extract_major(&version).unwrap(), 17);
    }

    #[test]
    fn parses_legacy_version() {
        assert_eq!(extract_major("1.8.0_392").unwrap(), 8);
    }

    #[test]
    fn parses_21() {
        assert_eq!(extract_major("21").unwrap(), 21);
    }
}
