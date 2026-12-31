//! Inicio automático real de Crox en Windows (HKCU Run) y minimizado al arrancar.
//! No requiere permisos de administrador: usa la clave del usuario actual.

pub fn run_command_line(exe: &std::path::Path, start_minimized: bool) -> String {
    if start_minimized { format!("\"{}\" --minimized", exe.display()) } else { format!("\"{}\"", exe.display()) }
}

/// Crea o elimina el valor HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Crox.
/// Usa reg.exe con ventana oculta para no depender de crates adicionales.
pub fn sync(enabled: bool, start_minimized: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("No se pudo resolver la ruta de Crox: {e}"))?;
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    #[cfg(windows)]
    let status = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if enabled {
            let cmd = run_command_line(&exe, start_minimized);
            std::process::Command::new("reg").args(["add", key, "/v", "Crox", "/t", "REG_SZ", "/d", &cmd, "/f"]).creation_flags(CREATE_NO_WINDOW).status()
        } else {
            std::process::Command::new("reg").args(["delete", key, "/v", "Crox", "/f"]).creation_flags(CREATE_NO_WINDOW).status()
        }
    };
    #[cfg(not(windows))]
    let status: Result<std::process::ExitStatus, std::io::Error> = { let _ = (enabled, start_minimized, key); Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "solo Windows")) };
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(_) if !enabled => Ok(()), // borrar un valor inexistente no es un error
        Ok(s) => Err(format!("reg.exe terminó con {}", s)),
        Err(e) => Err(format!("No se pudo ejecutar reg.exe: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_command_quotes_exe_and_flag() {
        let p = std::path::Path::new(r"C:\Program Files\Crox\Crox.exe");
        assert_eq!(run_command_line(p, false), "\"C:\\Program Files\\Crox\\Crox.exe\"");
        assert_eq!(run_command_line(p, true), "\"C:\\Program Files\\Crox\\Crox.exe\" --minimized");
    }
}
