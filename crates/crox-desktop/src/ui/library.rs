use crox_core::i18n::tr;
use egui::{RichText, Vec2};

use crate::app::{CroxApp, LibraryFilter, LibraryLayout, Route, SortOrder};
use crate::ui::{accent_button, badge, card, col, section_title};

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();

    ui.horizontal(|ui| {
        section_title(ui, &p, tr(lang, "Mis juegos", "My games"), Some(tr(lang, "Detecta automáticamente tu biblioteca de Steam y permite añadir juegos .exe locales.", "Auto-detects your Steam library and lets you add custom local .exe games.")));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if accent_button(ui, &p, tr(lang, "+ Añadir .exe", "+ Add .exe"), Vec2::new(125.0, 32.0)) {
                app.show_add_game_modal = true;
            }
            if ui.button(tr(lang, "↻ Re-escanear Steam", "↻ Rescan Steam")).clicked() {
                app.rescan_steam();
            }
        });
    });

    ui.horizontal_wrapped(|ui| {
        for (f, lbl) in [
            (LibraryFilter::All, tr(lang, "Todos", "All")),
            (LibraryFilter::Installed, tr(lang, "Instalados / Steam", "Installed / Steam")),
            (LibraryFilter::Favorites, tr(lang, "Favoritos", "Favorites")),
            (LibraryFilter::Running, tr(lang, "En curso", "Running")),
        ] {
            if ui.selectable_label(app.library_filter == f, lbl).clicked() { app.library_filter = f; }
        }
        ui.separator();
        for (s, lbl) in [
            (SortOrder::Rank, tr(lang, "Jugados / Rank", "Recent / Rank")),
            (SortOrder::Name, "A–Z"),
            (SortOrder::MostPlayed, tr(lang, "Más jugados", "Most played")),
        ] {
            if ui.selectable_label(app.sort_order == s, lbl).clicked() { app.sort_order = s; }
        }
        ui.separator();
        if ui.selectable_label(app.library_layout == LibraryLayout::Grid, tr(lang, "Cuadrícula", "Grid")).clicked() { app.library_layout = LibraryLayout::Grid; }
        if ui.selectable_label(app.library_layout == LibraryLayout::List, tr(lang, "Lista", "List")).clicked() { app.library_layout = LibraryLayout::List; }
    });

    ui.add_space(10.0);
    let q = app.search_query.trim().to_lowercase();
    let mut items: Vec<_> = app.state.games.iter()
        .filter(|g| q.is_empty() || g.title.to_lowercase().contains(&q) || g.exe_name.to_lowercase().contains(&q))
        .filter(|g| match app.library_filter {
            LibraryFilter::All => true,
            LibraryFilter::Favorites => g.favorite,
            LibraryFilter::Installed => g.is_installed(),
            LibraryFilter::Running => app.running_pid_for(&g.exe_name).is_some(),
        })
        .map(|g| (g.id.clone(), g.title.clone(), g.platform.clone(), g.exe_name.clone(), g.size_label(), g.accent_rgb, g.mods.len(), g.favorite, g.steam_app_id, app.running_pid_for(&g.exe_name).is_some(), g.total_play_minutes, g.autoclip_rank))
        .collect();

    match app.sort_order {
        SortOrder::Rank => items.sort_by_key(|i| (i.11.unwrap_or(999), i.1.to_lowercase())),
        SortOrder::Name => items.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase())),
        SortOrder::MostPlayed => items.sort_by(|a, b| b.10.cmp(&a.10)),
    }

    let mut toggle_fav = None;
    let mut open_id = None;
    let mut play_id = None;

    match app.library_layout {
        LibraryLayout::Grid => {
            ui.columns(2, |cols| {
                for (idx, (id, title, platform, exe, size, rgb, mods, fav, steam, run, mins, rank)) in items.into_iter().enumerate() {
                    let c = &mut cols[idx % 2];
                    card(c, &p, |ui| {
                        ui.horizontal(|ui| {
                            let (bar, _) = ui.allocate_exact_size(Vec2::new(6.0, 44.0), egui::Sense::hover());
                            ui.painter().rect_filled(bar, 3.0, col(rgb));
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&title).size(15.0).strong());
                                ui.label(RichText::new(format!("{platform} · {exe} · {size}")).color(col(p.text_muted)).size(11.3));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button(if fav { "★" } else { "☆" }).clicked() { toggle_fav = Some(id.clone()); }
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            badge(ui, &format!("{mods} mods"), col(p.surface_alt), col(p.text_primary));
                            if steam.is_some() { badge(ui, "STEAM", col(p.accent_soft), col(p.accent)); }
                            if let Some(r) = rank { badge(ui, &format!("#{r} AutoClip"), col(p.surface_alt), col(p.cyan)); }
                            if run { badge(ui, "EN CURSO", col(p.success), col(p.accent_text)); }
                            if mins > 0 { badge(ui, &format!("{mins}m"), col(p.surface_alt), col(p.text_muted)); }
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if accent_button(ui, &p, tr(lang, "Personalizar", "Customize"), Vec2::new(115.0, 28.0)) { open_id = Some(id.clone()); }
                            if ui.button(tr(lang, "▶ Jugar", "▶ Play")).clicked() { play_id = Some(id.clone()); }
                        });
                    });
                    c.add_space(10.0);
                }
            });
        }
        LibraryLayout::List => {
            for (id, title, platform, exe, size, rgb, mods, fav, steam, run, mins, _) in items {
                card(ui, &p, |ui| {
                    ui.horizontal(|ui| {
                        let (bar, _) = ui.allocate_exact_size(Vec2::new(5.0, 24.0), egui::Sense::hover());
                        ui.painter().rect_filled(bar, 2.0, col(rgb));
                        ui.label(RichText::new(&title).strong().size(13.8));
                        ui.label(RichText::new(format!("{platform} · {exe} · {size}")).color(col(p.text_muted)).size(11.3));
                        if steam.is_some() { badge(ui, "STEAM", col(p.accent_soft), col(p.accent)); }
                        if run { badge(ui, "LIVE", col(p.success), col(p.accent_text)); }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if accent_button(ui, &p, tr(lang, "Abrir", "Open"), Vec2::new(72.0, 26.0)) { open_id = Some(id.clone()); }
                            if ui.button(if fav { "★" } else { "☆" }).clicked() { toggle_fav = Some(id.clone()); }
                            ui.label(RichText::new(format!("{mods} mods · {mins}m")).color(col(p.text_muted)).size(11.5));
                        });
                    });
                });
                ui.add_space(6.0);
            }
        }
    }

    if let Some(id) = toggle_fav {
        if let Some(g) = app.state.find_game_mut(&id) { g.favorite = !g.favorite; app.mark_dirty(); }
    }
    if let Some(id) = play_id { app.start_session(&id); }
    if let Some(id) = open_id { app.navigate(Route::Game(id)); }
}