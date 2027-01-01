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

/// Splits a user-provided launch options string into CLI arguments, respecting
/// double/single quotes and simple backslash escapes.
pub fn split_launch_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(q) if c == '\\' && q == '"' => {
                if let Some(next) = chars.next() { current.push(next); }
            }
            Some(_) => current.push(c),
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c.is_whitespace() => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            None => current.push(c),
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

pub fn launch_executable(exe_path: &str) -> Result<u32, String> {
    launch_executable_with_args(exe_path, "")
}

pub fn launch_executable_with_args(exe_path: &str, args: &str) -> Result<u32, String> {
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
    let parsed_args = split_launch_args(args);
    if !parsed_args.is_empty() {
        cmd.args(&parsed_args);
    }
    let child = cmd.spawn().map_err(|e| format!("No se pudo lanzar: {e}"))?;
    Ok(child.id())
}

/// Launches a real Steam title via the `steam://rungameid/<appid>` URI protocol.
pub fn launch_steam_game(app_id: u32) -> Result<(), String> {
    launch_steam_game_with_args(app_id, "")
}

/// Launches a real Steam title with optional launch options via `steam://run/<id>//<args>/`.
pub fn launch_steam_game_with_args(app_id: u32, args: &str) -> Result<(), String> {
    let trimmed = args.trim();
    let uri = if trimmed.is_empty() {
        format!("steam://rungameid/{app_id}")
    } else {
        let encoded = trimmed.replace(' ', "%20").replace('"', "%22");
        format!("steam://run/{app_id}//{encoded}/")
    };
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", &uri])
            .spawn()
            .map_err(|e| format!("Error abriendo Steam: {e}"))?;
    }
    #[cfg(not(windows))]
    let _ = uri;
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

#[cfg(test)]
mod tests {
    use super::split_launch_args;

    #[test]
    fn splits_launch_options_with_quotes() {
        let a = split_launch_args(r#"-dx12 -skipintro +connect "127.0.0.1:27015" 'single quoted'"#);
        assert_eq!(a, vec!["-dx12", "-skipintro", "+connect", "127.0.0.1:27015", "single quoted"]);
        assert!(split_launch_args("   ").is_empty());
    }
}
