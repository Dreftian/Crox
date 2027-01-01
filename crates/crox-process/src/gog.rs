//! Read-only discovery of installed GOG Galaxy games via Windows registry.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::steam::find_main_exe;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GogGame {
    pub game_id: String,
    pub display_name: String,
    pub install_dir: PathBuf,
    pub exe_name: String,
    pub exe_path: Option<PathBuf>,
    pub size_bytes: u64,
    pub version: String,
}

#[cfg(windows)]
pub fn discover_gog_games() -> Vec<GogGame> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for root in [
        r"HKLM\SOFTWARE\WOW6432Node\GOG.com\Games",
        r"HKLM\SOFTWARE\GOG.com\Games",
    ] {
        let Ok(res) = std::process::Command::new("reg")
            .args(["query", root, "/s"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        else {
            continue;
        };
        if !res.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&res.stdout);
        for g in parse_gog_reg_output(&text) {
            if seen.insert(g.game_id.clone()) {
                out.push(g);
            }
        }
    }
    out.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
    out
}

#[cfg(not(windows))]
pub fn discover_gog_games() -> Vec<GogGame> {
    Vec::new()
}

/// Parses `reg query <GOG Games> /s` output into structured entries.
/// Pure function so it can be unit-tested without registry access.
pub fn parse_gog_reg_output(text: &str) -> Vec<GogGame> {
    struct Draft {
        key_id: String,
        game_id: Option<String>,
        name: Option<String>,
        path: Option<String>,
        exe: Option<String>,
        ver: Option<String>,
    }

    fn flush(d: Draft, out: &mut Vec<GogGame>) {
        let Some(path_str) = d.path.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) else { return; };
        let game_id = d.game_id.filter(|s| !s.trim().is_empty()).unwrap_or(d.key_id);
        if game_id.trim().is_empty() { return; }
        let display_name = d.name.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| format!("GOG {game_id}"));
        let install_dir = PathBuf::from(&path_str);
        let exe_raw = d.exe.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let mut exe_path = exe_raw.as_ref().map(|e| {
            let p = Path::new(e);
            if p.is_absolute() { p.to_path_buf() } else { install_dir.join(p) }
        });
        if exe_path.as_ref().map(|p| !p.is_file()).unwrap_or(true) && install_dir.is_dir() {
            exe_path = find_main_exe(&install_dir, 3);
        }
        let exe_name = exe_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .or_else(|| exe_raw.as_deref().and_then(|e| Path::new(e).file_name()).map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| format!("{game_id}.exe"));
        let version = d.ver.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "GOG".into());
        out.push(GogGame {
            game_id: game_id.trim().to_string(),
            display_name: display_name.trim().to_string(),
            install_dir,
            exe_name,
            exe_path,
            size_bytes: 0,
            version,
        });
    }

    let mut out = Vec::new();
    let mut current: Option<Draft> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() { continue; }
        if line.starts_with("HKEY_") {
            if let Some(d) = current.take() { flush(d, &mut out); }
            let key_id = line.rsplit('\\').next().unwrap_or("").trim().to_string();
            // Skip the root Games key itself.
            if key_id.eq_ignore_ascii_case("Games") || !key_id.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            current = Some(Draft {
                key_id,
                game_id: None,
                name: None,
                path: None,
                exe: None,
                ver: None,
            });
            continue;
        }
        let Some(ref mut d) = current else { continue; };
        // reg.exe lines have the form: `<name>    REG_SZ    <value>`
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 || !parts[1].starts_with("REG_") {
            continue;
        }
        let field = parts[0];
        let value = line
            .split_once(parts[1])
            .map(|(_, rest)| rest.trim().to_string())
            .unwrap_or_default();
        match field {
            "gameID" => d.game_id = Some(value),
            "gameName" => d.name = Some(value),
            "path" => d.path = Some(value),
            "exe" => d.exe = Some(value),
            "ver" => d.ver = Some(value),
            _ => {}
        }
    }
    if let Some(d) = current.take() { flush(d, &mut out); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gog_reg_query_output() {
        let sample = r#"
HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\GOG.com\Games

HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\GOG.com\Games\1207658924
    gameID    REG_SZ    1207658924
    gameName    REG_SZ    The Witcher 3: Wild Hunt
    path    REG_SZ    C:\GOG Games\Witcher 3
    exe    REG_SZ    C:\GOG Games\Witcher 3\bin\x64\witcher3.exe
    ver    REG_SZ    4.04
"#;
        let parsed = parse_gog_reg_output(sample);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].game_id, "1207658924");
        assert_eq!(parsed[0].display_name, "The Witcher 3: Wild Hunt");
        assert_eq!(parsed[0].exe_name, "witcher3.exe");
        assert_eq!(parsed[0].version, "4.04");
    }
}