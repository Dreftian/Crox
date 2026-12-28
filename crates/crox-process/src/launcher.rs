use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct CaptureFile {
    pub name: String,
    pub path: String,
    pub size_mb: f32,
    pub kind: String,
}

pub fn launch_executable(exe_path: &str) -> Result<u32, String> {
    let path = Path::new(exe_path.trim());
    if !path.exists() {
        return Err(format!("El archivo no existe: {}", path.display()));
    }
    if path.extension().and_then(|e| e.to_str()).map(|e| !e.eq_ignore_ascii_case("exe")).unwrap_or(true) {
        return Err("Solo se permiten archivos .exe".to_string());
    }
    let mut cmd = Command::new(path);
    if let Some(parent) = path.parent() {
        cmd.current_dir(parent);
    }
    let child = cmd.spawn().map_err(|e| format!("No se pudo lanzar: {e}"))?;
    Ok(child.id())
}

/// Launches a real Steam title via the `steam://rungameid/<appid>` URI protocol.
pub fn launch_steam_game(app_id: u32) -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", &format!("steam://rungameid/{app_id}")])
            .spawn()
            .map_err(|e| format!("Error abriendo Steam: {e}"))?;
    }
    Ok(())
}

pub fn open_folder(folder_path: &str, create_if_missing: bool) -> Result<(), String> {
    let path = Path::new(folder_path.trim());
    if create_if_missing && !path.exists() {
        fs::create_dir_all(path).map_err(|e| format!("No se pudo crear carpeta: {e}"))?;
    }
    #[cfg(windows)]
    {
        Command::new("explorer.exe")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Error abriendo Explorador: {e}"))?;
    }
    Ok(())
}

pub fn open_file_default(file_path: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", file_path])
            .spawn()
            .map_err(|e| format!("No se pudo abrir archivo: {e}"))?;
    }
    Ok(())
}

/// Lists real video and screenshot files in the configured captures directory.
pub fn scan_capture_files(folder_path: &str) -> Vec<CaptureFile> {
    let path = Path::new(folder_path.trim());
    let Ok(entries) = fs::read_dir(path) else { return Vec::new() };
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() { continue; }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let kind = match ext.as_str() {
            "mp4" | "mkv" | "webm" | "mov" | "avi" => "VIDEO",
            "png" | "jpg" | "jpeg" | "webp" => "IMG",
            _ => continue,
        };
        let size_mb = entry.metadata().map(|m| m.len() as f32 / 1_048_576.0).unwrap_or(0.0);
        files.push(CaptureFile {
            name: entry.file_name().to_string_lossy().to_string(),
            path: p.to_string_lossy().to_string(),
            size_mb,
            kind: kind.to_string(),
        });
    }
    files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    files
}