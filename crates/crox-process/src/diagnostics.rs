//! Non-invasive environment diagnostics addressing the top WeMod/Wand support issues:
//! loopback blocking (e.g. AdGuard localhost filter), AV false positives, storefront
//! detection, and running game architecture/build compatibility.

use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use crate::scanner::ProcessInfo;
use crate::sysprobe::HardwareProbe;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone)]
pub struct DiagnosticCheck {
    pub status: CheckStatus,
    pub title_es: String,
    pub title_en: String,
    pub detail_es: String,
    pub detail_en: String,
    pub hint_es: String,
    pub hint_en: String,
}

pub struct DiagnosticsInput<'a> {
    pub steam_count: usize,
    pub epic_count: usize,
    pub gog_count: usize,
    pub xbox_count: usize,
    pub probe: &'a HardwareProbe,
    pub processes: &'a [ProcessInfo],
    pub connected_label: Option<String>,
    pub window_offscreen_recovered: bool,
}

/// Tests whether a temporary loopback TCP socket on 127.0.0.1 accepts connections.
pub fn check_loopback_health() -> bool {
    let Ok(listener) = TcpListener::bind("127.0.0.1:0") else { return false; };
    let Ok(addr) = listener.local_addr() else { return false; };
    let _ = listener.set_nonblocking(true);
    TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_ok()
}

/// Detects known local HTTP/localhost filtering software by process name only (read-only).
pub fn detect_network_filters(processes: &[ProcessInfo]) -> Vec<String> {
    const KNOWN: &[(&str, &str)] = &[
        ("adguard", "AdGuard"),
        ("fiddler", "Fiddler"),
        ("charles", "Charles Proxy"),
        ("mitmproxy", "mitmproxy"),
    ];
    let mut found = Vec::new();
    for proc_info in processes {
        let lower = proc_info.name.to_lowercase();
        for (needle, label) in KNOWN {
            if lower.contains(needle) && !found.iter().any(|f| f == label) {
                found.push((*label).to_string());
            }
        }
    }
    found
}

pub fn run_environment_diagnostics(input: &DiagnosticsInput<'_>) -> Vec<DiagnosticCheck> {
    let mut checks = Vec::new();

    // 1. Loopback connectivity (catches local firewall/proxy interference)
    if check_loopback_health() {
        checks.push(DiagnosticCheck {
            status: CheckStatus::Ok,
            title_es: "Loopback local (127.0.0.1)".into(),
            title_en: "Local loopback (127.0.0.1)".into(),
            detail_es: "El backend local responde correctamente sin bloqueos.".into(),
            detail_en: "Local backend accepts connections without blocking.".into(),
            hint_es: String::new(),
            hint_en: String::new(),
        });
    } else {
        checks.push(DiagnosticCheck {
            status: CheckStatus::Fail,
            title_es: "Loopback local bloqueado (127.0.0.1)".into(),
            title_en: "Local loopback blocked (127.0.0.1)".into(),
            detail_es: "No se pudo abrir/conectar un socket local en 127.0.0.1.".into(),
            detail_en: "Could not open/connect a local socket on 127.0.0.1.".into(),
            hint_es: "Revisa el firewall o desactiva el filtro de localhost (ej. en AdGuard).".into(),
            hint_en: "Check your firewall or disable localhost filtering (e.g. in AdGuard).".into(),
        });
    }

    // 2. Network filter hint (specifically reported on WeMod community #378279)
    let filters = detect_network_filters(input.processes);
    if filters.is_empty() {
        checks.push(DiagnosticCheck {
            status: CheckStatus::Ok,
            title_es: "Filtros de tráfico local".into(),
            title_en: "Local traffic filters".into(),
            detail_es: "No se detectaron filtros conocidos (AdGuard/proxy) en ejecución.".into(),
            detail_en: "No known traffic filters (AdGuard/proxy) detected running.".into(),
            hint_es: String::new(),
            hint_en: String::new(),
        });
    } else {
        let joined = filters.join(", ");
        checks.push(DiagnosticCheck {
            status: CheckStatus::Warn,
            title_es: "Filtro de red detectado".into(),
            title_en: "Traffic filter detected".into(),
            detail_es: format!("En ejecución: {joined}."),
            detail_en: format!("Running: {joined}."),
            hint_es: "Si los mods se quedan cargando, excluye el .exe del juego y localhost en ese filtro.".into(),
            hint_en: "If mods hang while attaching, exclude the game .exe and localhost in that filter.".into(),
        });
    }

    // 3. Antivirus products
    if input.probe.av_products.is_empty() {
        checks.push(DiagnosticCheck {
            status: CheckStatus::Ok,
            title_es: "Antivirus".into(),
            title_en: "Antivirus".into(),
            detail_es: "Sin antivirus de terceros reportados por SecurityCenter2.".into(),
            detail_en: "No third-party antivirus reported by SecurityCenter2.".into(),
            hint_es: "Si un mod falla al escribir memoria, añade exclusión para Crox solo si confías en el binario.".into(),
            hint_en: "If memory writing fails, add a Crox exclusion only if you trust the binary.".into(),
        });
    } else {
        let joined = input.probe.av_products.join(", ");
        checks.push(DiagnosticCheck {
            status: CheckStatus::Warn,
            title_es: "Antivirus activos detectados".into(),
            title_en: "Active antivirus detected".into(),
            detail_es: joined,
            detail_en: input.probe.av_products.join(", "),
            hint_es: "Algunos AV bloquean OpenProcess/WriteProcessMemory. Verifica exclusiones si hay errores.".into(),
            hint_en: "Some AVs block OpenProcess/WriteProcessMemory. Check exclusions if errors occur.".into(),
        });
    }

    // 4. Storefronts
    let total = input.steam_count + input.epic_count + input.gog_count + input.xbox_count;
    checks.push(DiagnosticCheck {
        status: if total > 0 { CheckStatus::Ok } else { CheckStatus::Warn },
        title_es: "Tiendas detectadas".into(),
        title_en: "Detected storefronts".into(),
        detail_es: format!("{total} juegos · Steam {} · Epic {} · GOG {} · Xbox {}", input.steam_count, input.epic_count, input.gog_count, input.xbox_count),
        detail_en: format!("{total} games · Steam {} · Epic {} · GOG {} · Xbox {}", input.steam_count, input.epic_count, input.gog_count, input.xbox_count),
        hint_es: if total == 0 { "Puedes añadir cualquier .exe manualmente con 'Añadir juego'.".into() } else { String::new() },
        hint_en: if total == 0 { "You can add any .exe manually via 'Add game'.".into() } else { String::new() },
    });

    // 5. Connected game / motor real
    match &input.connected_label {
        Some(lbl) => checks.push(DiagnosticCheck {
            status: CheckStatus::Ok,
            title_es: "Motor real conectado".into(),
            title_en: "Live engine attached".into(),
            detail_es: lbl.clone(),
            detail_en: lbl.clone(),
            hint_es: String::new(),
            hint_en: String::new(),
        }),
        None => checks.push(DiagnosticCheck {
            status: CheckStatus::Warn,
            title_es: "Motor real en espera".into(),
            title_en: "Live engine idle".into(),
            detail_es: "No hay ningún proceso verificado conectado ahora mismo (solo RE2 v5.00 x86 tiene motor activo).".into(),
            detail_en: "No verified process is attached right now (only RE2 v5.00 x86 has an active engine).".into(),
            hint_es: "Abre el juego y pulsa Jugar; para juegos x64 el motor sigue pendiente.".into(),
            hint_en: "Launch the game and click Play; x64 engine support is still pending.".into(),
        }),
    }

    // 6. Window monitor recovery
    checks.push(DiagnosticCheck {
        status: CheckStatus::Ok,
        title_es: "Posición de ventana".into(),
        title_en: "Window placement".into(),
        detail_es: if input.window_offscreen_recovered {
            "Se corrigió una posición guardada fuera de pantalla al iniciar.".into()
        } else {
            "Coordenadas dentro de pantalla visible.".into()
        },
        detail_en: if input.window_offscreen_recovered {
            "Recovered a saved off-screen window position on startup.".into()
        } else {
            "Window coordinates are inside a visible display.".into()
        },
        hint_es: String::new(),
        hint_en: String::new(),
    });

    // 7. System RAM & CPU
    checks.push(DiagnosticCheck {
        status: CheckStatus::Ok,
        title_es: "Sistema y memoria".into(),
        title_en: "System and memory".into(),
        detail_es: format!("{} · {} núcleos · RAM en uso {}% (Crox: {} MB)", input.probe.os, input.probe.logical_cores, input.probe.memory.memory_load_pct, input.probe.memory.self_ram_mb),
        detail_en: format!("{} · {} cores · RAM load {}% (Crox: {} MB)", input.probe.os, input.probe.logical_cores, input.probe.memory.memory_load_pct, input.probe.memory.self_ram_mb),
        hint_es: String::new(),
        hint_en: String::new(),
    });

    checks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_health_passes_locally() {
        assert!(check_loopback_health());
    }

    #[test]
    fn detects_adguard_and_proxies_case_insensitively() {
        let procs = vec![
            ProcessInfo { pid: 10, name: "AdguardSvc.exe".into(), threads: 8, ram_mb: 50.0 },
            ProcessInfo { pid: 11, name: "notepad.exe".into(), threads: 1, ram_mb: 10.0 },
        ];
        let f = detect_network_filters(&procs);
        assert_eq!(f, vec!["AdGuard".to_string()]);
    }
}
