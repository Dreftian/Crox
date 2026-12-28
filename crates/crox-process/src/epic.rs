use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::steam::find_main_exe;

/// One installed Epic Games title discovered from Epic Games Launcher manifests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpicGame {
    pub app_name: String,
    pub display_name: String,
    pub install_dir: PathBuf,
    pub exe_name: String,
    pub exe_path: Option<PathBuf>,
    pub size_bytes: u64,
    pub version: String,
}

pub fn discover_epic_games() -> Vec<EpicGame> {
    let program_data = std::env::var_os("ProgramData")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    let mut manifest_dirs = vec![program_data.join("Epic").join("EpicGamesLauncher").join("Data").join("Manifests")];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        manifest_dirs.push(PathBuf::from(local).join("EpicGamesLauncher").join("Data").join("Manifests"));
    }
    if let Some(extra) = std::env::var_os("EPIC_MANIFESTS_DIR") {
        manifest_dirs.insert(0, PathBuf::from(extra));
    }

    let mut out: Vec<EpicGame> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for dir in manifest_dirs {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.extension().map(|e| e.eq_ignore_ascii_case("item")).unwrap_or(false) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else { continue };
            if let Some(game) = parse_epic_manifest(&text) {
                if seen.insert(game.app_name.clone()) {
                    out.push(game);
                }
            }
        }
    }

    // Older launchers only wrote LauncherInstalled.dat; use it when no .item manifests exist.
    if out.is_empty() {
        let dat = program_data.join("Epic").join("UnrealEngineLauncher").join("LauncherInstalled.dat");
        if let Ok(text) = fs::read_to_string(dat) {
            out = parse_epic_launcher_installed(&text);
        }
    }
    out.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
    out
}

/// Parses a single .item JSON manifest. Pure function so it can be tested without an Epic install.
pub fn parse_epic_manifest(text: &str) -> Option<EpicGame> {
    let root: Value = serde_json::from_str(text).ok()?;
    if root.get("bIsIncompleteInstall").and_then(Value::as_bool).unwrap_or(false) {
        return None;
    }
    let app_name = root.get("AppName")?.as_str()?.trim().to_string();
    if app_name.is_empty() {
        return None;
    }
    let install_raw = root.get("InstallLocation")?.as_str()?.trim();
    if install_raw.is_empty() {
        return None;
    }
    let install_dir = PathBuf::from(install_raw);
    let display_name = root
        .get("DisplayName")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&app_name)
        .to_string();
    let launch_exe = root.get("LaunchExecutable").and_then(Value::as_str).unwrap_or("").trim();
    let mut exe_path = if launch_exe.is_empty() { None } else { Some(install_dir.join(launch_exe)) };
    if exe_path.as_ref().map(|p| !p.is_file()).unwrap_or(true) {
        exe_path = find_main_exe(&install_dir, 4);
    }
    let exe_name = exe_path
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .or_else(|| Path::new(launch_exe).file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| format!("{app_name}.exe"));
    let size_bytes = match root.get("InstallSize") {
        Some(Value::Number(n)) => n.as_u64().unwrap_or(0),
        Some(Value::String(s)) => s.parse::<u64>().unwrap_or(0),
        _ => 0,
    };
    let version = root.get("AppVersion").and_then(Value::as_str).unwrap_or("Epic").to_string();
    Some(EpicGame { app_name, display_name, install_dir, exe_name, exe_path, size_bytes, version })
}

fn parse_epic_launcher_installed(text: &str) -> Vec<EpicGame> {
    let Ok(root) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    let Some(items) = root.get("InstallationList").and_then(Value::as_array) else { return Vec::new() };
    let mut out = Vec::new();
    for item in items {
        let (Some(app_name), Some(location)) = (
            item.get("AppName").and_then(Value::as_str),
            item.get("InstallLocation").and_then(Value::as_str),
        ) else { continue };
        if app_name.trim().is_empty() || location.trim().is_empty() { continue; }
        let install_dir = PathBuf::from(location);
        let exe_path = find_main_exe(&install_dir, 4);
        let exe_name = exe_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{app_name}.exe"));
        out.push(EpicGame {
            app_name: app_name.to_string(),
            display_name: item.get("DisplayName").and_then(Value::as_str).unwrap_or(app_name).to_string(),
            install_dir,
            exe_name,
            exe_path,
            size_bytes: item.get("InstallSize").and_then(Value::as_u64).unwrap_or(0),
            version: item.get("AppVersion").and_then(Value::as_str).unwrap_or("Epic").to_string(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_epic_item_manifest_fields() {
        let json = r#"{
            "FormatVersion": 0,
            "DisplayName": "Sample Epic Game",
            "InstallLocation": "C:/Games/Epic/SampleEpic",
            "LaunchExecutable": "Binaries/Win64/Sample.exe",
            "InstallSize": 123456789,
            "AppName": "SampleEpicApp",
            "AppVersion": "1.2.3",
            "bIsIncompleteInstall": false
        }"#;
        let g = parse_epic_manifest(json).expect("manifest should parse");
        assert_eq!(g.app_name, "SampleEpicApp");
        assert_eq!(g.display_name, "Sample Epic Game");
        assert_eq!(g.install_dir, PathBuf::from("C:/Games/Epic/SampleEpic"));
        assert_eq!(g.exe_name, "Sample.exe");
        assert_eq!(g.size_bytes, 123456789);
        assert_eq!(g.version, "1.2.3");
    }

    #[test]
    fn skips_incomplete_install_and_bad_manifest() {
        assert!(parse_epic_manifest(r#"{"AppName":"X","InstallLocation":"C:/X","bIsIncompleteInstall":true}"#).is_none());
        assert!(parse_epic_manifest("not json").is_none());
    }
}
