use crox_core::i18n::tr;
use egui::RichText;

use crate::app::CroxApp;
use crate::ui::{badge, card, col, section_title};

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();

    section_title(
        ui,
        &p,
        tr(lang, "Ingeniería Inversa: Wand 12.82.0 vs Crox v1.0.0", "Reverse Engineering: Wand 12.82.0 vs Crox v1.0.0"),
        Some(tr(lang, "Comparativa verificada contra C:\\Users\\Dreitz\\AppData\\Local\\Wand.", "Verified comparison against C:\\Users\\Dreitz\\AppData\\Local\\Wand.")),
    );

    card(ui, &p, |ui| {
        egui::Grid::new("arch_cmp").striped(true).num_columns(3).spacing([24.0, 8.0]).show(ui, |ui| {
            ui.label(RichText::new(tr(lang, "Subsistema", "Subsystem")).strong().color(col(p.text_muted)));
            ui.label(RichText::new("Wand 12.82.0 (Electron)").strong().color(col(p.warning)));
            ui.label(RichText::new("Crox v1.0.0 (Rust)").strong().color(col(p.accent)));
            ui.end_row();
            for (k, w, r) in [
                ("Ventana / Header", "1440×825, frame:false, HeaderHeight: 60", "1440×825, header 60px exacto"),
                ("Temas CSS", "13 temas [data-theme=...] en Panda CSS", "13 temas exactos en hex"),
                ("Tamaño binario", "Wand.exe 246 MB (1,324.9 MB carpeta)", "crox-desktop.exe ~5 MB"),
                ("RAM en vivo", "1,203.8–1,263 MB (7 procesos en bandeja)", "1 proceso nativo OpenGL"),
                ("Servicio auxiliar", "WandAuxiliaryService.exe (.NET/Named Pipes)", "crox-process (ToolHelp32 + RAM + GlobalMemory)"),
                ("Detección juegos", "Registro / WMI / LauncherProxy", "Escáner real Steam VDF/ACF + .exe local"),
                ("Control Remoto", "Wand Remote vía nube (Pusher/API)", "Servidor HTTP LAN real + PIN 6 dígitos"),
                ("Overlay / Mira", "overlay.html offscreen + focus-dot", "Viewport flotante always-on-top + Focus Dot"),
                ("Audio feedback", "4 packs MP3 (Boopie/Melodic/Percussive/Retro)", "4 packs sintetizados Win32 Beep"),
                ("Instalador", "Squirrel.Windows (per-user %LOCALAPPDATA%)", "NSIS per-user (%LOCALAPPDATA%\\Crox) sin UAC"),
                ("Motor mods", "trainerlib v6 / CELib / tophat v2.11", "Trait TrainerBackend + SafeLocalBackend"),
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
        badge(ui, "MÓDULOS NATIVOS VERIFICADOS EN WAND", col(p.accent_soft), col(p.accent));
        ui.add_space(6.0);
        for line in [
            "• TrainerLib_x64/x86.dll v6.0.0.0 + CELib_x64/x86.dll v6.0.0.0 + tophat_service v2.11.0.0",
            "• Plugins: LuaExecutor, CodeDecompiler, ContractRuntime, InputCapture, Overlay, UnityCodeReader",
            "• Capture: OBS 31.0.0 (NVENC/QSV/x264/FFmpeg/WASAPI) + we-graphics-hook v1.8.6.0",
            "• WandAuxiliaryService.exe v12.0.0: Named Pipes, GlobalMemoryStatusEx, NtSuspend/ResumeProcess, AddAvExclusion",
        ] {
            ui.label(RichText::new(line).color(col(p.text_muted)).size(12.2));
        }
    });
}