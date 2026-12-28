use crox_core::i18n::tr;
use egui::{RichText, Vec2};

use crate::app::CroxApp;
use crate::ui::{accent_button, badge, card, col, section_title};

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();

    ui.horizontal(|ui| {
        section_title(ui, &p, tr(lang, "Mejores momentos y Capturas", "Highlights & Captures"), Some(tr(lang, "Lee tus vídeos/capturas reales en disco y registra eventos Tier A/B (autoclip_ranked.json).", "Reads real video/image files on disk and logs Tier A/B highlight events.")));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if accent_button(ui, &p, tr(lang, "+ Registrar highlight", "+ Log highlight"), Vec2::new(155.0, 32.0)) {
                app.trigger_clip_event("Crox", "Highlight manual Tier A", 'A', vec!["Manual".into()]);
                app.notify("Highlight registrado", false);
            }
            if ui.button(tr(lang, "↻ Escanear carpeta", "↻ Rescan folder")).clicked() {
                app.refresh_captures();
            }
        });
    });

    ui.horizontal(|ui| {
        if ui.selectable_label(app.clip_tier_filter.is_none(), tr(lang, "Todos", "All")).clicked() { app.clip_tier_filter = None; }
        if ui.selectable_label(app.clip_tier_filter == Some('A'), "Tier A").clicked() { app.clip_tier_filter = Some('A'); }
        if ui.selectable_label(app.clip_tier_filter == Some('B'), "Tier B").clicked() { app.clip_tier_filter = Some('B'); }
        ui.separator();
        if ui.button(tr(lang, "Abrir carpeta de capturas", "Open captures folder")).clicked() {
            let _ = crox_process::open_folder(&app.state.settings.capture_folder, true);
        }
        ui.label(RichText::new(&app.state.settings.capture_folder).color(col(p.text_muted)).size(11.0));
    });

    ui.add_space(10.0);
    ui.label(RichText::new(format!("{} ({})", tr(lang, "ARCHIVOS REALES EN CARPETA", "REAL FILES IN FOLDER"), app.capture_files.len())).color(col(p.text_muted)).size(11.0).strong());
    ui.add_space(4.0);
    if app.capture_files.is_empty() {
        card(ui, &p, |ui| {
            ui.label(RichText::new(tr(lang, "Sin archivos .mp4/.mkv/.webm/.png/.jpg todavía. Coloca tus clips aquí o pulsa «Abrir carpeta de capturas».", "No .mp4/.mkv/.webm/.png/.jpg files yet. Drop clips here or click Open captures folder.")).color(col(p.text_muted)));
        });
    } else {
        for f in app.capture_files.iter().take(20) {
            card(ui, &p, |ui| {
                ui.horizontal(|ui| {
                    badge(ui, &f.kind, col(p.accent_soft), col(p.accent));
                    ui.label(RichText::new(&f.name).strong());
                    ui.label(RichText::new(format!("{:.1} MB", f.size_mb)).color(col(p.text_muted)).size(11.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(tr(lang, "Abrir", "Open")).clicked() { let _ = crox_process::open_file_default(&f.path); }
                    });
                });
            });
            ui.add_space(5.0);
        }
    }

    ui.add_space(12.0);
    ui.label(RichText::new(tr(lang, "REGISTRO DE EVENTOS HIGHLIGHT", "HIGHLIGHT EVENT LOG")).color(col(p.text_muted)).size(11.0).strong());
    ui.add_space(4.0);
    let mut toggle_fav = None;
    let mut delete_id = None;
    for clip in &app.state.clips {
        if let Some(t) = app.clip_tier_filter { if clip.tier != t { continue; } }
        card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                let t_bg = if clip.tier == 'A' { col(p.accent_soft) } else { col(p.surface_alt) };
                let t_fg = if clip.tier == 'A' { col(p.accent) } else { col(p.text_muted) };
                badge(ui, &format!("TIER {}", clip.tier), t_bg, t_fg);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&clip.event_label).size(14.0).strong());
                    ui.label(RichText::new(format!("{} · {} · {}s · Mods: {}", clip.game_title, clip.created_at, clip.duration_secs, clip.active_mods.join(", "))).color(col(p.text_muted)).size(11.5));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("🗑").clicked() { delete_id = Some(clip.id.clone()); }
                    if ui.small_button(if clip.favorite { "★" } else { "☆" }).clicked() { toggle_fav = Some(clip.id.clone()); }
                });
            });
        });
        ui.add_space(6.0);
    }
    if let Some(id) = toggle_fav {
        if let Some(c) = app.state.clips.iter_mut().find(|c| c.id == id) { c.favorite = !c.favorite; app.mark_dirty(); }
    }
    if let Some(id) = delete_id { app.state.clips.retain(|c| c.id != id); app.mark_dirty(); }
}