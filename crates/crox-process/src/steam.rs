use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct SteamGame {
    pub app_id: u32,
    pub name: String,
    pub install_dir: PathBuf,
    pub exe_name: String,
    pub exe_path: Option<PathBuf>,
    pub size_bytes: u64,
    pub build_id: String,
}

/// Full discovery: manifests plus the largest plausible game executable in each install folder.
pub fn discover_steam_games() -> Vec<SteamGame> {
    discover_steam(true)
}

/// Fast discovery used by the live library watcher: reads only appmanifest files.
pub fn discover_steam_manifests() -> Vec<SteamGame> {
    discover_steam(false)
}

fn discover_steam(scan_executables: bool) -> Vec<SteamGame> {
    let mut roots = vec![
        PathBuf::from(r"C:\Program Files (x86)\Steam"),
        PathBuf::from(r"C:\Program Files\Steam"),
    ];
    if let Some(env) = std::env::var_os("STEAM_ROOT") {
        roots.insert(0, PathBuf::from(env));
    }

    // Parse libraryfolders.vdf for secondary drives/libraries.
    let mut found_libs: Vec<PathBuf> = Vec::new();
    for root in &roots {
        let vdf = root.join("steamapps").join("libraryfolders.vdf");
        if vdf.exists() {
            found_libs.push(root.clone());
            if let Ok(content) = fs::read_to_string(&vdf) {
                for line in content.lines() {
                    if let Some((k, v)) = parse_vdf_kv(line) {
                        if k == "path" {
                            let p = PathBuf::from(v);
                            if !found_libs.contains(&p) {
                                found_libs.push(p);
                            }
                        }
                    }
                }
            }
        }
    }
    if found_libs.is_empty() {
        roots.retain(|p| p.join("steamapps").exists());
        found_libs = roots;
    }

    let mut games = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();
    for lib in found_libs {
        let steamapps = lib.join("steamapps");
        let Ok(entries) = fs::read_dir(&steamapps) else { continue };
        for entry in entries.flatten() {
            let fname = entry.file_name().to_string_lossy().to_string();
            if !fname.starts_with("appmanifest_") || !fname.ends_with(".acf") {
                continue;
            }
            let Ok(text) = fs::read_to_string(entry.path()) else { continue };
            let mut app_id: Option<u32> = None;
            let mut name = String::new();
            let mut install_rel = String::new();
            let mut size_bytes: u64 = 0;
            let mut build_id = String::new();
            for line in text.lines() {
                if let Some((k, v)) = parse_vdf_kv(line) {
                    match k.as_str() {
                        "appid" => app_id = v.parse::<u32>().ok(),
                        "name" => name = v,
                        "installdir" => install_rel = v,
                        "SizeOnDisk" => size_bytes = v.parse::<u64>().unwrap_or(0),
                        "buildid" => build_id = v,
                        _ => {}
                    }
                }
            }
            let Some(id) = app_id else { continue };
            // Skip Steamworks Common Redistributables and the Wallpaper Engine utility.
            if id == 228980 || id == 431960 || name.is_empty() || !seen_ids.insert(id) {
                continue;
            }
            let install_dir = steamapps.join("common").join(&install_rel);
            let exe_path = if scan_executables { find_main_exe(&install_dir, 4) } else { None };
            let exe_name = exe_path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| if scan_executables { format!("{install_rel}.exe") } else { String::new() });
            games.push(SteamGame {
                app_id: id,
                name,
                install_dir,
                exe_name,
                exe_path,
                size_bytes,
                build_id,
            });
        }
    }
    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    games
}

fn parse_vdf_kv(line: &str) -> Option<(String, String)> {
    let mut quoted = Vec::new();
    let mut in_q = false;
    let mut cur = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\\' && in_q {
            // VDF escapes both quotes and backslashes; keep the literal next character.
            if let Some(next) = chars.next() {
                cur.push(next);
            }
            continue;
        }
        if c == '"' {
            if in_q {
                quoted.push(std::mem::take(&mut cur));
                in_q = false;
            } else {
                in_q = true;
            }
        } else if in_q {
            cur.push(c);
        }
    }
    if quoted.len() >= 2 { Some((quoted[0].clone(), quoted[1].clone())) } else { None }
}

pub(crate) fn find_main_exe(dir: &Path, depth: u8) -> Option<PathBuf> {
    let mut best: Option<(u64, PathBuf)> = None;
    walk_exe(dir, depth, &mut best);
    best.map(|(_, p)| p)
}

fn walk_exe(dir: &Path, depth: u8, best: &mut Option<(u64, PathBuf)>) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_dir() {
            let dn = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            if matches!(dn.as_str(), "_commonredist" | "redist" | "directx" | "installers" | "crashreport" | "engine" | "epicwebhelper") {
                continue;
            }
            walk_exe(&p, depth - 1, best);
        } else if p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("exe")).unwrap_or(false) {
            let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            let bad = ["unins", "crash", "redist", "setup", "vcredist", "dxsetup", "handler", "helper", "updater", "unitycrash", "repair", "vconsole", "benchmark", "launcher_helper", "eac_", "bootstrap", "prereq", "cef"];
            if bad.iter().any(|b| name.contains(b)) {
                continue;
            }
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if best.as_ref().map(|(s, _)| size > *s).unwrap_or(true) {
                *best = Some((size, p));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vdf_kv_parser_works() {
        assert_eq!(parse_vdf_kv("  \"appid\"\t\"2050650\""), Some(("appid".into(), "2050650".into())));
        assert_eq!(parse_vdf_kv("  \"path\"\t\"C:\\\\Games\\\\Steam\""), Some(("path".into(), "C:\\Games\\Steam".into())));
    }
}
