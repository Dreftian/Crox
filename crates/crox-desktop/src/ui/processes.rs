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
        tr(lang, "Procesos y Telemetría de Windows", "Windows Processes & Telemetry"),
        Some(tr(lang, "Reemplazo nativo en Rust de WandAuxiliaryService (ToolHelp32 + GetProcessMemoryInfo + GlobalMemoryStatusEx).", "Native Rust replacement for WandAuxiliaryService (ToolHelp32 + GetProcessMemoryInfo + GlobalMemoryStatusEx).")),
    );

    card(ui, &p, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("RAM Total: {:.1} GB", app.telemetry.total_ram_mb as f32 / 1024.0)).strong());
            ui.label(RichText::new(format!("En uso: {:.1} GB ({}%)", app.telemetry.used_ram_mb as f32 / 1024.0, app.telemetry.memory_load_pct)).color(col(p.accent)));
            ui.label(RichText::new(format!("Libre: {:.1} GB", app.telemetry.avail_ram_mb as f32 / 1024.0)).color(col(p.text_muted)));
            ui.label(RichText::new(format!("Crox: {:.1} MB", app.telemetry.self_ram_mb)).color(col(p.success)).strong());
        });
    });
    ui.add_space(10.0);

    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut app.process_search).hint_text(tr(lang, "Filtrar proceso (ej. wand, steam, re4)...", "Filter process (e.g. wand, steam, re4)...")).desired_width(320.0));
        if ui.button(tr(lang, "↻ Actualizar ahora", "↻ Refresh now")).clicked() { app.refresh_processes(); }
        badge(ui, &format!("{} procesos", app.processes.len()), col(p.accent_soft), col(p.accent));
    });
    ui.add_space(10.0);

    let q = app.process_search.trim().to_lowercase();
    let filtered: Vec<_> = app.processes.iter()
        .filter(|pr| q.is_empty() || pr.name.to_lowercase().contains(&q) || pr.pid.to_string().contains(&q))
        .take(120).cloned().collect();

    let mut attach_name: Option<String> = None;
    card(ui, &p, |ui| {
        egui::Grid::new("proc_grid").striped(true).num_columns(5).spacing([22.0, 6.0]).show(ui, |ui| {
            ui.label(RichText::new("PID").strong().color(col(p.text_muted)));
            ui.label(RichText::new(tr(lang, "Ejecutable", "Executable")).strong().color(col(p.text_muted)));
            ui.label(RichText::new("RAM (MB)").strong().color(col(p.text_muted)));
            ui.label(RichText::new(tr(lang, "Hilos", "Threads")).strong().color(col(p.text_muted)));
            ui.label(RichText::new(tr(lang, "Acción", "Action")).strong().color(col(p.text_muted)));
            ui.end_row();
            for pr in &filtered {
                ui.label(RichText::new(pr.pid.to_string()).color(col(p.accent)));
                ui.label(&pr.name);
                ui.label(RichText::new(format!("{:.1}", pr.ram_mb)).color(col(p.cyan)));
                ui.label(RichText::new(pr.threads.to_string()).color(col(p.text_muted)));
                if ui.small_button(tr(lang, "+ Perfil", "+ Profile")).clicked() { attach_name = Some(pr.name.clone()); }
                ui.end_row();
            }
        });
    });

    if let Some(name) = attach_name {
        app.new_game_title = name.trim_end_matches(".exe").to_string();
        app.new_game_exe = name;
        app.show_add_game_modal = true;
    }
}