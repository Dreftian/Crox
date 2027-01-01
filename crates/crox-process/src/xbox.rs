//! Read-only discovery of installed Xbox / PC Game Pass titles.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::steam::find_main_exe;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XboxGame {
    pub package_id: String,
    pub display_name: String,
    pub install_dir: PathBuf,
    pub exe_name: String,
    pub exe_path: Option<PathBuf>,
    pub size_bytes: u64,
    pub version: String,
}

pub fn discover_xbox_games() -> Vec<XboxGame> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(extra) = std::env::var_os("XBOX_GAMES_DIR") {
        roots.push(PathBuf::from(extra));
    }
    #[cfg(windows)]
    {
        for drive in 'C'..='Z' {
            let base = PathBuf::from(format!("{drive}:\\XboxGames"));
            if base.is_dir() {
                roots.push(base);
            }
        }
    }
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(&root) else { continue; };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() { continue; }
            let folder_name = entry.file_name().to_string_lossy().to_string();
            if folder_name.starts_with('.') { continue; }
            let content_dir = if path.join("Content").is_dir() {
                path.join("Content")
            } else {
                path.clone()
            };
            let cfg_path = content_dir.join("MicrosoftGame.config");
            let parsed_cfg = fs::read_to_string(&cfg_path)
                .ok()
                .and_then(|xml| parse_microsoft_game_config(&xml));
            // Skip non-game directories lacking both MicrosoftGame.config and executables.
            let Some((cfg_name, cfg_exe)) = parsed_cfg else {
                continue;
            };
            let display_name = if cfg_name.trim().is_empty() { folder_name.clone() } else { cfg_name };
            let package_id = folder_name.clone();
            if !seen.insert(package_id.clone()) { continue; }
            let mut exe_path = if cfg_exe.trim().is_empty() {
                None
            } else {
                Some(content_dir.join(cfg_exe.trim()))
            };
            if exe_path.as_ref().map(|p| !p.is_file()).unwrap_or(true) {
                exe_path = find_main_exe(&content_dir, 3);
            }
            let exe_name = exe_path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .or_else(|| Path::new(&cfg_exe).file_name().map(|n| n.to_string_lossy().to_string()))
                .unwrap_or_else(|| format!("{folder_name}.exe"));
            out.push(XboxGame {
                package_id,
                display_name,
                install_dir: content_dir,
                exe_name,
                exe_path,
                size_bytes: 0,
                version: "Game Pass".into(),
            });
        }
    }
    out.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
    out
}

/// Extracts `(display_name, executable)` from a `MicrosoftGame.config` XML string.
/// Pure function for easy testing without requiring an Xbox installation.
pub fn parse_microsoft_game_config(xml: &str) -> Option<(String, String)> {
    let name = extract_attr(xml, "ShellVisuals", "DefaultDisplayName")
        .or_else(|| extract_attr(xml, "Identity", "Name"))
        .unwrap_or_default();
    let exe = extract_attr(xml, "Executable", "Name").unwrap_or_default();
    if name.trim().is_empty() && exe.trim().is_empty() {
        return None;
    }
    Some((name.trim().to_string(), exe.trim().to_string()))
}

fn extract_attr(xml: &str, tag: &str, attr: &str) -> Option<String> {
    let needle = format!("<{tag}");
    let mut search = xml;
    while let Some(pos) = search.find(&needle) {
        let rest = &search[pos..];
        let after = rest.as_bytes().get(needle.len()).copied();
        if matches!(after, Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n') | Some(b'>') | Some(b'/')) {
            if let Some(end) = rest.find('>') {
                let head = &rest[..end];
                let attr_key = format!("{attr}=\"");
                if let Some(rel) = head.find(&attr_key) {
                    let a_rest = &head[rel + attr_key.len()..];
                    if let Some(a_end) = a_rest.find('"') {
                        return Some(a_rest[..a_end].replace("&amp;", "&"));
                    }
                }
            }
        }
        search = &rest[needle.len()..];
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_microsoft_game_config_xml() {
        let xml = r#"<Game configVersion="1">
  <Identity Name="Microsoft.Sample" Publisher="CN=Test" />
  <ExecutableList>
    <Executable Name="Binaries/SampleGame.exe" Id="Game" />
  </ExecutableList>
  <ShellVisuals DefaultDisplayName="Sample &amp; Demo" />
</Game>"#;
        let (name, exe) = parse_microsoft_game_config(xml).expect("should parse");
        assert_eq!(name, "Sample & Demo");
        assert_eq!(exe, "Binaries/SampleGame.exe");
    }
}
