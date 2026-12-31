use crox_core::i18n::tr;
use crox_core::model::Language;
use crox_core::theme::ThemePalette;
use egui::{Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};

use crate::app::{CroxApp, LibraryFilter, LibraryLayout, Route, SortOrder};
use crate::art::ArtCache;
use crate::ui::{col, fid, FONT_BOLD, FONT_SEMI};

#[derive(Clone)]
struct Item {
    id: String,
    title: String,
    platform: String,
    exe: String,
    mods: usize,
    favorite: bool,
    app_id: Option<u32>,
    running: bool,
    accent: [u8; 3],
}

fn chip(ui: &mut egui::Ui, pal: &ThemePalette, label: &str, active: bool) -> bool {
    let fill = if active { col(pal.surface_hover) } else { Color32::TRANSPARENT };
    let color = if active { col(pal.text_primary) } else { col(pal.text_muted) };
    ui.add(egui::Button::new(RichText::new(label).font(fid(12.0, FONT_SEMI)).color(color)).fill(fill).stroke(Stroke::NONE).corner_radius(CornerRadius::same(16)).min_size(Vec2::new(0.0, 30.0))).clicked()
}

fn ellipsize(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars { s.to_string() } else { format!("{}…", s.chars().take(max_chars.saturating_sub(1)).collect::<String>()) }
}
fn view_toggle(ui: &mut egui::Ui, pal: &ThemePalette, active: bool, grid: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(36.0, 36.0), Sense::click());
    let painter = ui.painter();
    if active { painter.circle_filled(r.center(), 18.0, col(pal.surface_hover)); }
    let c = if active { col(pal.text_primary) } else { col(pal.text_muted) };
    if grid { for dx in [-7.0_f32, 1.0] { for dy in [-7.0_f32, 1.0] { painter.rect_filled(Rect::from_min_size(r.center() + Vec2::new(dx, dy), Vec2::new(6.0, 6.0)), 1.5, c); } } }
    else { for k in -1..=1 { let y = r.center().y + k as f32 * 6.0; painter.rect_filled(Rect::from_min_size(Pos2::new(r.center().x - 8.0, y - 1.3), Vec2::new(16.0, 2.6)), 1.0, c); } }
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
fn paint_search(ui: &mut egui::Ui, color: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(16.0, 18.0), Sense::hover());
    let p = ui.painter();
    p.circle_stroke(r.left_center() + Vec2::new(6.0, 7.0), 5.0, Stroke::new(1.6_f32, color));
    p.line_segment([r.left_center() + Vec2::new(10.0, 11.0), r.left_center() + Vec2::new(14.5, 15.5)], Stroke::new(1.6_f32, color));
}


fn draw_grid(ui: &mut egui::Ui, art: &ArtCache, pal: &ThemePalette, lang: Language, items: &[Item], no_mods: bool, open: &mut Option<String>, launch: &mut Option<String>, fav: &mut Option<String>) {
    let avail = ui.available_width();
    let cols: usize = if avail > 980.0 { 5 } else if avail > 760.0 { 4 } else if avail > 540.0 { 3 } else { 2 };
    let gap = if avail > 700.0 { 16.0 } else { 10.0 };
    let cw = ((avail - gap * (cols.saturating_sub(1)) as f32) / cols as f32).max(118.0);
    let ih = cw * 215.0 / 460.0;
    for chunk in items.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (j, it) in chunk.iter().enumerate() {
                if j > 0 { ui.add_space(gap); }
                ui.allocate_ui_with_layout(Vec2::new(cw, ih + 44.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(cw);
                    let (r, _) = ui.allocate_exact_size(Vec2::new(cw, ih), Sense::hover());
                    if let Some(tid) = it.app_id.and_then(|id| art.row(id).or_else(|| art.cover(id))) {
                        egui::Image::new(egui::load::SizedTexture::new(tid, r.size())).fit_to_exact_size(r.size()).corner_radius(CornerRadius::same(10)).paint_at(ui, r);
                    } else {
                        ui.painter().rect_filled(r, 10.0, col(it.accent));
                        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, it.title.chars().next().unwrap_or('?').to_string(), fid(32.0, FONT_BOLD), Color32::from_rgb(18, 20, 24));
                    }
                    let resp = ui.interact(r, ui.id().with(("crox-lib-cover", &it.id)), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_stroke(r, 10.0, Stroke::new(1.4_f32, col(pal.text_primary)), egui::StrokeKind::Inside);
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        if no_mods { *launch = Some(it.id.clone()); } else { *open = Some(it.id.clone()); }
                    }
                    let resp2 = ui.interact(r, ui.id().with(("crox-lib-cover-double", &it.id)), Sense::click());
                    if resp2.double_clicked() && !no_mods { *open = Some(it.id.clone()); }
                    ui.add_space(7.0);
                    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(cw, 22.0), Sense::hover());
                    let t = ellipsize(&it.title, ((cw - 26.0).max(40.0) / 6.8) as usize);
                    ui.painter().text(Pos2::new(row_rect.left(), row_rect.center().y), Align2::LEFT_CENTER, t, FontId::proportional(13.4), col(pal.text_primary));
                    let star_rect = Rect::from_min_size(Pos2::new(row_rect.right() - 20.0, row_rect.top() + 1.0), Vec2::new(20.0, 20.0));
                    let sresp = ui.interact(star_rect, ui.id().with(("crox-lib-star", &it.id)), Sense::click());
                    let star = if it.favorite { "★" } else { "☆" };
                    let sc = if it.favorite { col(pal.accent) } else { col(pal.text_muted) };
                    ui.painter().text(star_rect.center(), Align2::CENTER_CENTER, star, FontId::proportional(15.5), sc);
                    if sresp.on_hover_cursor(CursorIcon::PointingHand).clicked() { *fav = Some(it.id.clone()); }
                    if no_mods {
                        ui.label(RichText::new(tr(lang, "Iniciar sin mods", "Launch without mods")).font(fid(10.5, FONT_SEMI)).color(col(pal.text_muted)));
                    } else if it.running {
                        ui.label(RichText::new(tr(lang, "En ejecución", "Running")).font(fid(10.5, FONT_SEMI)).color(col(pal.success)));
                    }
                });
            }
        });
        ui.add_space(9.0);
    }
}

fn draw_list(ui: &mut egui::Ui, app: &CroxApp, items: &[Item], open: &mut Option<String>, launch: &mut Option<String>, fav: &mut Option<String>) {
    let pal = app.palette();
    let lang = app.lang();
    let avail = ui.available_width();
    for it in items {
        let (r, _) = ui.allocate_exact_size(Vec2::new(avail, 78.0), Sense::hover());
        ui.painter().rect_filled(r, 12.0, col(pal.surface));
        let img = egui::Rect::from_min_size(egui::pos2(r.left() + 10.0, r.top() + 11.0), Vec2::new(106.0, 56.0));
        if let Some(tid) = it.app_id.and_then(|id| app.art.cover(id)) {
            egui::Image::new(egui::load::SizedTexture::new(tid, img.size())).fit_to_exact_size(img.size()).corner_radius(CornerRadius::same(8)).paint_at(ui, img);
        } else {
            ui.painter().rect_filled(img, 8.0, col(it.accent));
            ui.painter().text(img.center(), egui::Align2::CENTER_CENTER, it.title.chars().next().unwrap_or('?').to_string(), fid(22.0, FONT_BOLD), Color32::from_rgb(18, 20, 24));
        }
        ui.painter().text(egui::pos2(img.right() + 14.0, img.top() + 8.0), egui::Align2::LEFT_TOP, &it.title, fid(15.5, FONT_BOLD), col(pal.text_primary));
        let meta = if it.mods > 0 {
            format!("{} · {} mods · {}", it.platform, it.mods, it.exe)
        } else {
            format!("{} · {} · {}", it.platform, tr(lang, "No admite mods", "Mods not supported"), it.exe)
        };
        ui.painter().text(egui::pos2(img.right() + 14.0, img.top() + 34.0), egui::Align2::LEFT_TOP, meta, fid(11.4, FONT_SEMI), col(pal.text_muted));
        let click = ui.interact(egui::Rect::from_min_max(egui::pos2(r.left(), r.top()), egui::pos2(r.right() - 250.0, r.bottom())), ui.id().with(("crox-lib-row", &it.id)), Sense::click());
        if click.clicked() {
            if it.mods == 0 { *launch = Some(it.id.clone()); } else { *open = Some(it.id.clone()); }
        }
        // Right-hand controls use a child UI positioned over the row.
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(egui::pos2(r.right() - 300.0, r.top() + 20.0), egui::pos2(r.right() - 12.0, r.bottom() - 10.0))).layout(Layout::right_to_left(Align::Center)));
        let star = if it.favorite { "★" } else { "☆" };
        if child.add(egui::Button::new(RichText::new(star).font(fid(17.0, FONT_SEMI)).color(if it.favorite { col(pal.accent) } else { col(pal.text_muted) })).frame(false)).clicked() { *fav = Some(it.id.clone()); }
        if it.mods > 0 {
            if child.add(egui::Button::new(RichText::new(tr(lang, "Abrir", "Open")).font(fid(12.5, FONT_BOLD)).color(col(pal.accent_text))).fill(col(pal.accent)).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(72.0, 28.0))).clicked() { *open = Some(it.id.clone()); }
            if it.running { child.label(RichText::new(tr(lang, "EN CURSO", "RUNNING")).font(fid(10.5, FONT_BOLD)).color(col(pal.success))); }
        } else if child.add(egui::Button::new(RichText::new(tr(lang, "Iniciar sin mods", "Launch without mods")).font(fid(12.0, FONT_SEMI)).color(col(pal.text_primary))).fill(col(pal.surface_hover)).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(148.0, 28.0))).clicked() {
            *launch = Some(it.id.clone());
        }
        ui.add_space(8.0);
    }
}

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let pal = app.palette();
    let lang = app.lang();
    let pal_for_ui = pal.clone();

    // Header: "Mis juegos" + grid/list toggle (Wand Biblioteca).
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(lang, "Mis juegos", "My games")).font(fid(30.0, FONT_BOLD)).color(col(pal.text_primary)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if view_toggle(ui, &pal, app.library_layout == LibraryLayout::List, false) { app.library_layout = LibraryLayout::List; }
            ui.add_space(2.0);
            if view_toggle(ui, &pal, app.library_layout == LibraryLayout::Grid, true) { app.library_layout = LibraryLayout::Grid; }
        });
    });
    ui.add_space(14.0);
    // Search pill + round "Ir" button.
    ui.horizontal(|ui| {
        egui::Frame::new().fill(col(pal.surface_alt)).corner_radius(CornerRadius::same(19)).inner_margin(egui::Margin::symmetric(15, 7)).show(ui, |ui| {
            ui.horizontal(|ui| {
                paint_search(ui, col(pal.text_muted));
                let desired = (ui.available_width().min(340.0) - 8.0).max(140.0);
                ui.add(egui::TextEdit::singleline(&mut app.library_search).frame(false).hint_text(RichText::new(tr(lang, "Buscar", "Search")).color(col(pal.text_muted))).text_color(col(pal.text_primary)).font(fid(13.5, FONT_SEMI)).desired_width(desired));
                if !app.library_search.is_empty() {
                    if ui.add(egui::Button::new(RichText::new("×").color(col(pal.text_muted))).frame(false)).clicked() { app.library_search.clear(); }
                }
            });
        });
        ui.add_space(6.0);
        let go = ui.add(egui::Button::new(RichText::new(tr(lang, "Ir", "Go")).font(fid(12.0, FONT_SEMI)).color(col(pal.text_primary))).fill(col(pal.surface_alt)).stroke(Stroke::NONE).corner_radius(CornerRadius::same(18)).min_size(Vec2::new(36.0, 34.0)));
        if go.clicked() { ui.ctx().memory_mut(|m| m.request_focus(egui::Id::NULL)); }
    });
    ui.add_space(14.0);
    // Filter + sort chips.
    ui.horizontal_wrapped(|ui| {
        if chip(ui, &pal, tr(lang, "Todos", "All"), app.library_filter != LibraryFilter::Favorites) { app.library_filter = LibraryFilter::All; }
        if chip(ui, &pal, tr(lang, "★  Favoritos", "★  Favorites"), app.library_filter == LibraryFilter::Favorites) { app.library_filter = LibraryFilter::Favorites; }
        ui.add_space(6.0);
        ui.label(RichText::new(tr(lang, "Ordenar por", "Sort by")).font(fid(12.0, FONT_SEMI)).color(col(pal.text_muted)));
        if chip(ui, &pal, tr(lang, "Jugado recientemente", "Recently played"), app.sort_order != SortOrder::Name) { app.sort_order = SortOrder::Rank; }
        if chip(ui, &pal, "A-Z", app.sort_order == SortOrder::Name) { app.sort_order = SortOrder::Name; }
        ui.add_space(10.0);
        ui.menu_button(RichText::new("...").font(fid(13.0, FONT_BOLD)).color(col(pal.text_muted)), |ui| {
            if ui.button(tr(lang, "+ Añadir .exe", "+ Add .exe")).clicked() { app.show_add_game_modal = true; ui.close_menu(); }
            if ui.button(tr(lang, "↻ Re-escanear", "↻ Rescan")).clicked() { app.rescan_steam(); ui.close_menu(); }
        });
    });
    ui.add_space(14.0);

    let q = app.library_search.trim().to_lowercase();
    let mut items: Vec<Item> = app.state.games.iter()
        .filter(|g| q.is_empty() || g.title.to_lowercase().contains(&q) || g.exe_name.to_lowercase().contains(&q))
        .filter(|g| app.library_filter != LibraryFilter::Favorites || g.favorite)
        .map(|g| Item {
            id: g.id.clone(), title: g.title.clone(), platform: g.platform.clone(), exe: g.exe_name.clone(), mods: g.mods.len(), favorite: g.favorite,
            app_id: g.steam_app_id, running: app.running_pid_for(&g.exe_name).is_some(), accent: g.accent_rgb,
        })
        .collect();
    match app.sort_order {
        SortOrder::Name => items.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase())),
        SortOrder::Rank => items.sort_by(|a, b| b.running.cmp(&a.running).then(crate::app::wand_display_rank(a.app_id).cmp(&crate::app::wand_display_rank(b.app_id))).then(a.title.to_lowercase().cmp(&b.title.to_lowercase()))),
    }
    let playable: Vec<Item> = items.iter().filter(|i| i.mods > 0).cloned().collect();
    let no_mods: Vec<Item> = items.iter().filter(|i| i.mods == 0).cloned().collect();

    let mut open_id: Option<String> = None;
    let mut launch_id: Option<String> = None;
    let mut toggle_fav: Option<String> = None;

    ui.label(RichText::new(format!("{} {}", tr(lang, "Listo para jugar", "Ready to play"), playable.len())).font(fid(15.0, FONT_BOLD)).color(col(pal.text_primary)));
    ui.add_space(12.0);
    match app.library_layout {
        LibraryLayout::Grid => draw_grid(ui, &app.art, &pal_for_ui, lang, &playable, false, &mut open_id, &mut launch_id, &mut toggle_fav),
        LibraryLayout::List => draw_list(ui, app, &playable, &mut open_id, &mut launch_id, &mut toggle_fav),
    }
    ui.add_space(14.0);
    ui.label(RichText::new(format!("{} {}", tr(lang, "Iniciar sin mods", "Launch without mods"), no_mods.len())).font(fid(15.0, FONT_BOLD)).color(col(pal.text_primary)));
    ui.add_space(10.0);
    if no_mods.is_empty() {
        ui.label(RichText::new(tr(lang, "Todos tus juegos detectados admiten mods.", "All detected games support mods.")).font(fid(12.0, FONT_SEMI)).color(col(pal.text_muted)));
    } else {
        ui.label(RichText::new(tr(lang, "Estos juegos no admiten scripts ni mods por su composición (multijugador competitivo o servicio online). Crox puede iniciarlos sin modificarlos.", "These games do not support scripts or mods because of their design (competitive multiplayer or online service). Crox can launch them unmodified.")).font(fid(11.6, FONT_SEMI)).color(col(pal.text_muted)));
        ui.add_space(10.0);
        match app.library_layout {
            LibraryLayout::Grid => draw_grid(ui, &app.art, &pal_for_ui, lang, &no_mods, true, &mut open_id, &mut launch_id, &mut toggle_fav),
            LibraryLayout::List => draw_list(ui, app, &no_mods, &mut open_id, &mut launch_id, &mut toggle_fav),
        }
    }

    if let Some(id) = toggle_fav {
        if let Some(g) = app.state.find_game_mut(&id) { g.favorite = !g.favorite; app.mark_dirty(); }
    }
    if let Some(id) = launch_id { app.launch_without_mods(&id); }
    else if let Some(id) = open_id { app.navigate(Route::Game(id)); }
}
