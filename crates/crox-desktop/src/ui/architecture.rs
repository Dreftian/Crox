use crox_core::i18n::tr;
use egui::RichText;

use crate::app::CroxApp;
use crate::local_backend::API_ROUTES;
use crate::ui::{badge, card, col, section_title};

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();

    section_title(
        ui,
        &p,
        tr(lang, "Backend local y arquitectura: Wand 12.82.0 vs Crox 1.16.1", "Local backend & architecture: Wand 12.82.0 vs Crox 1.16.1"),
        Some(tr(lang, "Evidencia verificada con REA 7.1.0 + daemon local `crox_desktop` en vivo (solo 127.0.0.1).", "Evidence verified with REA 7.1.0 + live local `crox_desktop` daemon (127.0.0.1 only).")),
    );

    // ---------- Estado en vivo del servidor local crox_desktop ----------
    card(ui, &p, |ui| {
        badge(ui, "SERVIDOR LOCAL EN VIVO (CROX_DESKTOP)", col(p.accent_soft), col(p.accent));
        ui.add_space(6.0);
        if let Some(ref srv) = app.local_backend {
            let otlp = srv.otlp_stats();
            let reg = srv.registry_path.as_ref().map(|x| x.display().to_string()).unwrap_or_else(|| "—".into());
            ui.label(RichText::new(format!("Endpoint base: http://127.0.0.1:{}   ·   PID: {}", srv.port, srv.pid)).strong().color(col(p.text_primary)));
            ui.label(RichText::new(format!("service-ports.json: {reg}")).color(col(p.text_muted)).size(12.0));
            ui.label(RichText::new(format!("Sink OTLP local (/v1/*): {} trazas · {} métricas · {} logs · {} B (sin envío externo)", otlp.traces_received, otlp.metrics_received, otlp.logs_received, otlp.total_bytes)).color(col(p.text_muted)).size(12.0));
        } else {
            ui.label(RichText::new(tr(lang, "Backend local no disponible en esta sesión.", "Local backend unavailable in this session.")).color(col(p.warning)));
        }
        ui.add_space(6.0);
        let hw = &app.hardware_probe;
        let av = if hw.av_products.is_empty() { "Consultando / ninguno detectado".to_string() } else { hw.av_products.join(", ") };
        ui.label(RichText::new(format!("HardwareProbe: {} · {} núcleos · RAM {}/{} MB ({}%) · Proceso Crox {:.1} MB · Uptime {} s", hw.cpu_arch, hw.logical_cores, hw.memory.used_ram_mb, hw.memory.total_ram_mb, hw.memory.memory_load_pct, hw.memory.self_ram_mb, hw.uptime_secs)).color(col(p.text_primary)).size(12.0));
        ui.label(RichText::new(format!("Antivirus detectados (SecurityCenter2): {av}")).color(col(p.text_muted)).size(12.0));
    });

    ui.add_space(10.0);
    card(ui, &p, |ui| {
        egui::Grid::new("arch_cmp").striped(true).num_columns(3).spacing([24.0, 8.0]).show(ui, |ui| {
            ui.label(RichText::new(tr(lang, "Subsistema", "Subsystem")).strong().color(col(p.text_muted)));
            ui.label(RichText::new("Wand 12.82.0 (Electron)").strong().color(col(p.warning)));
            ui.label(RichText::new("Crox 1.16.1 (Rust)").strong().color(col(p.accent)));
            ui.end_row();
            for (k, w, r) in [
                ("Host-server local", "wand_desktop + service-ports.json", "crox_desktop (127.0.0.1:0) + service-ports.json"),
                ("Collector OTLP", "127.0.0.1:4318/v1/{traces,metrics,logs}", "POST /v1/{traces,metrics,logs} en memoria (sin salida)"),
                ("Servicio auxiliar", "WandAuxiliaryService.exe (.NET, 764 tipos)", "crox-process::sysprobe (RAM/CPU/uptime/AV)"),
                ("Control remoto", "Wand Remote vía nube (Pusher/API)", "remote_server.rs (HTTP LAN bajo demanda + PIN)"),
                ("IPC / API", "261 constantes ACTION_*/EVENT_* + /v3/*", "Estado tipado + 20 rutas REST locales (/api/routes)"),
                ("Motor de mods", "TrainerHost / CELib / Tophat RPC", "Hooks x86 propios (RE2 v5.00) + Lua 5.4 (timeout 3 s)"),
                ("Detección juegos", "Registro / WMI / GameLauncher.exe", "Escáner real Steam VDF/ACF + Epic + .exe local"),
                ("WS de mapas", "127.0.0.1:9091/ws (local dev)", "Pendiente (pines guardados en state.json)"),
                ("Nube y pagos", "api.wemod.com / realtime.wand.com", "No replicado (100 % local y sin cobros)"),
            ] {
                ui.label(RichText::new(k).strong());
                ui.label(RichText::new(w).color(col(p.text_muted)));
                ui.label(RichText::new(r).color(col(p.text_primary)));
                ui.end_row();
            }
        });
    });

    ui.add_space(10.0);
    card(ui, &p, |ui| {
        badge(ui, "RUTAS REST LOCALES DISPONIBLES", col(p.accent_soft), col(p.accent));
        ui.add_space(6.0);
        egui::Grid::new("arch_routes").striped(true).num_columns(3).spacing([14.0, 5.0]).show(ui, |ui| {
            for (m, path, desc) in API_ROUTES {
                ui.label(RichText::new(*m).strong().color(col(p.accent)).size(11.4));
                ui.label(RichText::new(*path).monospace().color(col(p.text_primary)).size(11.4));
                ui.label(RichText::new(*desc).color(col(p.text_muted)).size(11.4));
                ui.end_row();
            }
        });
    });
}
