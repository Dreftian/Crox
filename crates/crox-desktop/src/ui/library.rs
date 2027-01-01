use crox_core::i18n::tr;
use crox_core::model::Language;
use crox_core::theme::ThemePalette;
use egui::{Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};

use crate::app::{CroxApp, LibraryFilter, LibraryLayout, Route, SortOrder};
use crate::art::ArtCache;
use crate::ui::{col, fid, FONT_BOLD, FONT_SEMI};

// Wand 12.82.0 Biblioteca palette (dark shell); independent from the accent palette so
// the library looks the same in Crox's dark theme as in the reference capture.
const SEARCH_BG: [u8; 3] = [68, 70, 74]; // #44464A
const TRACK_BG: [u8; 3] = [35, 38, 44];
const SEG_ACTIVE: [u8; 3] = [86, 90, 96];
const FOCUS_CYAN: [u8; 3] = [72, 214, 232];
const COUNT_MUTED: [u8; 3] = [138, 142, 150];
const BRAND_TXT: [u8; 3] = [244, 245, 247];
const BRAND_MUTED: [u8; 3] = [206, 210, 218];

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

fn ellipsize(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars { s.to_string() } else { format!("{}…", s.chars().take(max_chars.saturating_sub(1)).collect::<String>()) }
}

fn paint_search(ui: &mut egui::Ui, color: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
    let p = ui.painter();
    p.circle_stroke(r.left_center() + Vec2::new(7.0, 7.0), 5.0, Stroke::new(1.7_f32, color));
    p.line_segment([r.left_center() + Vec2::new(11.0, 11.0), r.left_center() + Vec2::new(16.0, 16.0)], Stroke::new(1.7_f32, color));
}

/// Vector icons used inside the segmented filter/sort tracks.
fn paint_lib_icon(painter: &egui::Painter, c: Pos2, kind: &str, color: Color32) {
    let stroke = Stroke::new(1.5_f32, color);
    match kind {
        "grid" => {
            for dx in [-6.5_f32, 0.5] {
                for dy in [-6.5_f32, 0.5] {
                    painter.rect_filled(Rect::from_min_size(c + Vec2::new(dx, dy), Vec2::new(6.0, 6.0)), 1.2, color);
                }
            }
        }
        "star" => {
            let mut pts: Vec<Pos2> = Vec::with_capacity(10);
            for i in 0..10 {
                let rr = if i % 2 == 0 { 7.2 } else { 3.2 };
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                pts.push(c + Vec2::new(rr * a.cos(), rr * a.sin()));
            }
            painter.add(egui::Shape::closed_line(pts, stroke));
        }
        "clock" => {
            painter.circle_stroke(c, 7.0, stroke);
            painter.line_segment([c, c + Vec2::new(0.0, -4.4)], stroke);
            painter.line_segment([c, c + Vec2::new(3.2, 1.6)], stroke);
        }
        "az" => {
            painter.text(c + Vec2::new(-7.0, 0.0), Align2::CENTER_CENTER, "A", fid(10.2, FONT_BOLD), color);
            painter.line_segment([c + Vec2::new(-1.6, 0.0), c + Vec2::new(1.6, 0.0)], stroke);
            painter.text(c + Vec2::new(7.0, 0.0), Align2::CENTER_CENTER, "Z", fid(10.2, FONT_BOLD), color);
        }
        _ => {}
    }
}

/// Segmented capsule track (Wand: [Todos | Favoritos] · Ordenar por [Recientes | A-Z]).
fn segmented(ui: &mut egui::Ui, icon_w: f32, options: &[(&str, &str, bool)]) -> Option<usize> {
    let font = fid(12.4, FONT_SEMI);
    let p = ui.painter().clone();
    let mut widths: Vec<f32> = Vec::with_capacity(options.len());
    for (label, icon, _) in options {
        let tw = p.layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE).size().x;
        let iw = if icon.is_empty() { 0.0 } else { icon_w + 7.0 };
        widths.push((tw + iw + 26.0).ceil());
    }
    let total: f32 = widths.iter().sum::<f32>() + 6.0;
    let h = 36.0_f32;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, h), Sense::hover());
    p.rect_filled(rect, 18.0, col(TRACK_BG));
    let mut clicked: Option<usize> = None;
    let mut x = rect.left() + 3.0;
    for (i, (label, icon, active)) in options.iter().enumerate() {
        let seg = Rect::from_min_size(Pos2::new(x, rect.top() + 3.0), Vec2::new(widths[i] - 2.0, h - 6.0));
        let resp = ui.interact(seg, ui.id().with(("crox_lib_seg", label)), Sense::click());
        if *active {
            p.rect_filled(seg, 15.0, col(SEG_ACTIVE));
        } else if resp.hovered() {
            p.rect_filled(seg, 15.0, Color32::from_white_alpha(14));
        }
        let fg = if *active { col(BRAND_TXT) } else { col(BRAND_MUTED) };
        let mut tx = seg.left() + 13.0;
        if !icon.is_empty() {
            let ic = Pos2::new(tx + icon_w * 0.5, seg.center().y);
            paint_lib_icon(&p, ic, icon, fg);
            tx += icon_w + 7.0;
        }
        p.text(Pos2::new(tx, seg.center().y + 0.3), Align2::LEFT_CENTER, *label, font.clone(), fg);
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() { clicked = Some(i); }
        x += widths[i];
    }
    clicked
}

fn draw_grid(ui: &mut egui::Ui, art: &ArtCache, pal: &ThemePalette, lang: Language, items: &[Item], no_mods: bool, open: &mut Option<String>, launch: &mut Option<String>, fav: &mut Option<String>) {
    let _ = pal;
    let avail = ui.available_width();
    let gap = 16.0_f32;
    // Wand cards are 212x148 with a 208x97 cover; shrink the card width only when needed.
    let cols = (((avail + gap) / (212.0 + gap)).floor() as usize).clamp(1, 6);
    let cw = ((avail - gap * (cols.saturating_sub(1)) as f32) / cols as f32).min(212.0).max(110.0).floor();
    let ih = (cw * 97.0 / 208.0).round();
    let row_h = ih + 9.0 + 26.0 + 15.0;
    for chunk in items.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (j, it) in chunk.iter().enumerate() {
                if j > 0 { ui.add_space(gap); }
                ui.allocate_ui_with_layout(Vec2::new(cw, row_h), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(cw);
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(cw, ih), Sense::click());
                    let painter = ui.painter().clone();
                    painter.rect_filled(r, 8.0, col([40, 44, 50]));
                    if let Some(tid) = it.app_id.and_then(|id| art.row(id).or_else(|| art.cover(id))) {
                        egui::Image::new(egui::load::SizedTexture::new(tid, r.size())).fit_to_exact_size(r.size()).corner_radius(CornerRadius::same(8)).paint_at(ui, r);
                    } else {
                        painter.rect_filled(r, 8.0, col(it.accent));
                        painter.text(r.center(), Align2::CENTER_CENTER, it.title.chars().next().unwrap_or('?').to_string(), fid(32.0, FONT_BOLD), Color32::from_rgb(18, 20, 24));
                    }
                    let focused = resp.has_focus();
                    if resp.hovered() || focused {
                        painter.rect_filled(r, 8.0, Color32::from_white_alpha(if focused { 12 } else { 8 }));
                        // Wand focus ring: cyan 2px border around the cover.
                        painter.rect_stroke(r, 8.0, Stroke::new(2.0_f32, col(FOCUS_CYAN)), egui::StrokeKind::Inside);
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if no_mods {
                        // Corner badge for games that cannot be modded (launchable as-is).
                        let (label, font) = ("SIN MODS", fid(8.6, FONT_BOLD));
                        let g = painter.layout_no_wrap(label.to_owned(), font, col([122, 239, 244]));
                        let bw = g.size().x + 12.0;
                        let badge = Rect::from_min_size(Pos2::new(r.right() - bw - 6.0, r.top() + 6.0), Vec2::new(bw, 17.0));
                        painter.rect_filled(badge, 4.0, Color32::from_rgba_unmultiplied(22, 25, 30, 228));
                        painter.galley(Pos2::new(badge.left() + 6.0, badge.center().y - g.size().y * 0.5), g, col([122, 239, 244]));
                    }
                    let kb_activate = focused && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if resp.clicked() || kb_activate {
                        if no_mods { *launch = Some(it.id.clone()); } else { *open = Some(it.id.clone()); }
                    }
                    if resp.double_clicked() && !no_mods { *open = Some(it.id.clone()); }
                    ui.add_space(9.0);
                    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(cw, 26.0), Sense::hover());
                    let t = ellipsize(&it.title, ((cw - 34.0).max(40.0) / 7.2) as usize);
                    painter.text(Pos2::new(row_rect.left(), row_rect.center().y + 0.3), Align2::LEFT_CENTER, t, FontId::proportional(14.2), col(BRAND_TXT));
                    let star_rect = Rect::from_min_size(Pos2::new(row_rect.right() - 26.0, row_rect.top() + 1.0), Vec2::new(24.0, 24.0));
                    let sresp = ui.interact(star_rect, ui.id().with(("crox-lib-star", &it.id)), Sense::click());
                    paint_lib_icon(&painter, star_rect.center(), "star", if it.favorite { col(FOCUS_CYAN) } else { col([196, 200, 208]) });
                    if it.favorite { painter.circle_filled(star_rect.center(), 2.2, col(FOCUS_CYAN)); }
                    if sresp.on_hover_cursor(CursorIcon::PointingHand).clicked() { *fav = Some(it.id.clone()); }
                    ui.add_space(2.0);
                    let (sub_rect, _) = ui.allocate_exact_size(Vec2::new(cw, 13.0), Sense::hover());
                    if it.running {
                        painter.text(Pos2::new(sub_rect.left(), sub_rect.center().y), Align2::LEFT_CENTER, tr(lang, "En curso", "Running"), fid(10.6, FONT_SEMI), col([111, 224, 178]));
                    } else if no_mods {
                        painter.text(Pos2::new(sub_rect.left(), sub_rect.center().y), Align2::LEFT_CENTER, tr(lang, "Iniciar sin mods", "Launch without mods"), fid(10.6, FONT_SEMI), col([170, 174, 182]));
                    } else if it.mods > 0 {
                        painter.text(Pos2::new(sub_rect.left(), sub_rect.center().y), Align2::LEFT_CENTER, format!("{} {}", it.mods, tr(lang, "mods", "mods")), fid(10.6, FONT_SEMI), col([170, 174, 182]));
                    }
                });
            }
        });
        ui.add_space(12.0);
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
        let max_text_w = (r.right() - 300.0 - (img.right() + 14.0) - 12.0).max(40.0);
        let title_g = crate::ui::truncated_galley(ui.painter(), &it.title, fid(15.5, FONT_BOLD), col(pal.text_primary), max_text_w);
        ui.painter().galley(egui::pos2(img.right() + 14.0, img.top() + 8.0), title_g, col(pal.text_primary));
        let meta = if it.mods > 0 {
            format!("{} · {} mods · {}", it.platform, it.mods, it.exe)
        } else {
            format!("{} · {} · {}", it.platform, tr(lang, "No admite mods", "Mods not supported"), it.exe)
        };
        let meta_g = crate::ui::truncated_galley(ui.painter(), &meta, fid(11.4, FONT_SEMI), col(pal.text_muted), max_text_w);
        ui.painter().galley(egui::pos2(img.right() + 14.0, img.top() + 34.0), meta_g, col(pal.text_muted));
        let click = ui.interact(egui::Rect::from_min_max(egui::pos2(r.left(), r.top()), egui::pos2(r.right() - 250.0, r.bottom())), ui.id().with(("crox-lib-row", &it.id)), Sense::click());
        if click.clicked() {
            if it.mods == 0 { *launch = Some(it.id.clone()); } else { *open = Some(it.id.clone()); }
        }
        if click.hovered() {
            ui.painter().rect_stroke(r, 12.0, Stroke::new(1.6_f32, col(FOCUS_CYAN)), egui::StrokeKind::Inside);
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

/// Translates the Spanish genre chips on Home to the English genre tokens stored in the model.
fn genre_token(q: &str) -> &'static str {
    match q {
        "acción" => "action",
        "aventura" => "adventure",
        "casuales" => "casual",
        "lucha" => "fighting",
        "terror" => "horror",
        "mundo abierto" => "open world",
        "plataforma" => "platform",
        "puzzles" => "puzzle",
        "carreras" => "racing",
        "disparos" => "shooter",
        "simulación" => "simulation",
        "deportes" => "sports",
        "estrategia" => "strategy",
        "supervivencia" => "survival",
        "fps" => "fps",
        "rpg" => "rpg",
        "indie" => "indie",
        _ => "",
    }
}

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let pal = app.palette();
    let lang = app.lang();
    let pal_for_ui = pal.clone();
    let dark = pal.text_primary[0] > 128;

    // Header: "Mis juegos" + 88x36 grid/list capsule (Wand Biblioteca).
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(lang, "Mis juegos", "My games")).font(fid(30.0, FONT_BOLD)).color(col(pal.text_primary)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if view_capsule(ui, app, &pal, dark) {
                app.library_layout = if app.library_layout == LibraryLayout::Grid { LibraryLayout::List } else { LibraryLayout::Grid };
            }
        });
    });
    ui.add_space(16.0);

    // Search pill 360x40 (#44464A, radius 20) + round "Ir" button 41x40 (disabled while empty).
    let mut submit = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let avail = ui.available_width();
        let field_w = (avail - 49.0).clamp(120.0, 360.0);
        let (r, _) = ui.allocate_exact_size(Vec2::new(field_w, 40.0), Sense::hover());
        let painter = ui.painter().clone();
        painter.rect_filled(r, 20.0, col(SEARCH_BG));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(Pos2::new(r.left() + 16.0, r.top()), Pos2::new(r.right() - 12.0, r.bottom())))
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.spacing_mut().item_spacing.x = 8.0;
        let clear = child.horizontal(|ui| {
            paint_search(ui, col([196, 200, 208]));
            let has_text = !app.library_search.is_empty();
            let tw = (ui.available_width() - if has_text { 24.0 } else { 0.0 } - 2.0).max(50.0);
            let te = ui.add(
                egui::TextEdit::singleline(&mut app.library_search)
                    .id(egui::Id::new("crox_library_search"))
                    .frame(false)
                    .hint_text(RichText::new(tr(lang, "Buscar", "Search")).color(col([170, 174, 182])))
                    .text_color(if dark { col(BRAND_TXT) } else { col(pal.text_primary) })
                    .font(fid(13.5, FONT_SEMI))
                    .desired_width(tw),
            );
            if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { submit = true; }
            let mut cleared = false;
            if has_text {
                let (xr, xresp) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
                ui.painter().text(xr.center(), Align2::CENTER_CENTER, "×", fid(16.0, FONT_SEMI), col([196, 200, 208]));
                if xresp.on_hover_cursor(CursorIcon::PointingHand).clicked() { cleared = true; }
            }
            cleared
        }).inner;
        if clear { app.library_search.clear(); }
        // "Ir" round button.
        let enabled = !app.library_search.trim().is_empty();
        let (gr, gresp) = ui.allocate_exact_size(Vec2::new(41.0, 40.0), Sense::click());
        let gp = ui.painter().clone();
        let gfill = if !enabled { col(SEARCH_BG) } else if gresp.hovered() { col([110, 114, 122]) } else { col(SEG_ACTIVE) };
        gp.rect_filled(gr, 20.0, gfill);
        let gtxt = if enabled { if dark { col(BRAND_TXT) } else { col(pal.text_primary) } } else { col([132, 136, 144]) };
        gp.text(gr.center() + Vec2::new(0.0, 0.3), Align2::CENTER_CENTER, tr(lang, "Ir", "Go"), fid(12.4, FONT_SEMI), gtxt);
        if enabled {
            if gresp.on_hover_cursor(CursorIcon::PointingHand).clicked() { submit = true; }
        }
    });
    if submit { ui.ctx().memory_mut(|m| m.request_focus(egui::Id::NULL)); }
    ui.add_space(14.0);

    // Filter + sort segmented tracks with a hairline separator between them.
    let mut pick_filter: Option<usize> = None;
    let mut pick_sort: Option<usize> = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let filters = [
            (tr(lang, "Todos", "All"), "grid", app.library_filter != LibraryFilter::Favorites),
            (tr(lang, "Favoritos", "Favorites"), "star", app.library_filter == LibraryFilter::Favorites),
        ];
        if let Some(i) = segmented(ui, 15.0, &filters) { pick_filter = Some(i); }
        ui.add_space(4.0);
        let (sr, _) = ui.allocate_exact_size(Vec2::new(1.0, 24.0), Sense::hover());
        ui.painter().rect_filled(sr, 0.0, col([92, 95, 102]));
        ui.add_space(4.0);
        ui.label(RichText::new(tr(lang, "Ordenar por", "Sort by")).font(fid(12.4, FONT_SEMI)).color(if dark { col(BRAND_MUTED) } else { col(pal.text_muted) }));
        let sorts = [
            (tr(lang, "Jugado recientemente", "Recently played"), "clock", app.sort_order != SortOrder::Name),
            ("A-Z", "", app.sort_order == SortOrder::Name),
        ];
        if let Some(i) = segmented(ui, 16.0, &sorts) { pick_sort = Some(i); }
        ui.add_space(6.0);
        ui.menu_button(RichText::new("...").font(fid(15.0, FONT_BOLD)).color(col(BRAND_MUTED)), |ui| {
            if ui.button(tr(lang, "+ Añadir .exe", "+ Add .exe")).clicked() { app.show_add_game_modal = true; ui.close_menu(); }
            if ui.button(tr(lang, "↻ Re-escanear", "↻ Rescan")).clicked() { app.rescan_steam(); ui.close_menu(); }
        });
    });
    if let Some(i) = pick_filter { app.library_filter = if i == 1 { LibraryFilter::Favorites } else { LibraryFilter::All }; }
    if let Some(i) = pick_sort { app.sort_order = if i == 1 { SortOrder::Name } else { SortOrder::Rank }; }
    ui.add_space(16.0);

    let q = app.library_search.trim().to_lowercase();
    let gtoken = genre_token(&q);
    let mut items: Vec<Item> = app.state.games.iter()
        .filter(|g| {
            q.is_empty()
                || g.title.to_lowercase().contains(&q)
                || g.exe_name.to_lowercase().contains(&q)
                || g.platform.to_lowercase().contains(&q)
                || g.genre.to_lowercase().contains(&q)
                || (!gtoken.is_empty() && g.genre.to_lowercase().contains(gtoken))
        })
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

    let filtering = !q.is_empty() || app.library_filter != LibraryFilter::All;
    if playable.is_empty() && filtering {
        ui.label(RichText::new(tr(lang, "Ningún juego coincide con la búsqueda o los filtros seleccionados.", "No game matches the current search or filters.")).font(fid(13.0, FONT_SEMI)).color(col(pal.text_muted)));
        ui.add_space(14.0);
    } else if !playable.is_empty() || no_mods.is_empty() {
        let title = tr(lang, "Listo para jugar", "Ready to play");
        paint_heading(ui, &pal, title, playable.len());
        ui.add_space(12.0);
        match app.library_layout {
            LibraryLayout::Grid => draw_grid(ui, &app.art, &pal_for_ui, lang, &playable, false, &mut open_id, &mut launch_id, &mut toggle_fav),
            LibraryLayout::List => draw_list(ui, app, &playable, &mut open_id, &mut launch_id, &mut toggle_fav),
        }
        ui.add_space(10.0);
    }
    if !no_mods.is_empty() || (playable.is_empty() && !filtering && items.is_empty()) {
        let title = tr(lang, "Empieza a usar los mods con un juego gratis compatible", "Start using mods with a free compatible game");
        paint_heading(ui, &pal, title, no_mods.len());
        ui.add_space(10.0);
        if no_mods.is_empty() {
            ui.label(RichText::new(tr(lang, "Todos tus juegos detectados admiten mods.", "All detected games support mods.")).font(fid(12.0, FONT_SEMI)).color(col([170, 174, 182])));
        } else {
            ui.label(RichText::new(tr(lang, "Estos juegos no admiten scripts ni mods por su composición (multijugador competitivo o servicio online). Crox puede iniciarlos sin modificarlos.", "These games do not support scripts or mods because of their design (competitive multiplayer or online service). Crox can launch them unmodified.")).font(fid(11.6, FONT_SEMI)).color(col([170, 174, 182])));
            ui.add_space(12.0);
            match app.library_layout {
                LibraryLayout::Grid => draw_grid(ui, &app.art, &pal_for_ui, lang, &no_mods, true, &mut open_id, &mut launch_id, &mut toggle_fav),
                LibraryLayout::List => draw_list(ui, app, &no_mods, &mut open_id, &mut launch_id, &mut toggle_fav),
            }
        }
    }

    // Floating "↓ Todos" pill: resets search, filter and sort back to their defaults.
    let mut reset = false;
    if !app.library_search.is_empty() || app.library_filter != LibraryFilter::All {
        let ctx = ui.ctx().clone();
        egui::Area::new(egui::Id::new("crox_library_reset_pill"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, [0.0, -16.0])
            .show(&ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(28, 31, 36, 242))
                    .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(46)))
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(egui::Margin::symmetric(18, 8))
                    .show(ui, |ui| {
                        let label = format!("↓ {}", tr(lang, "Todos", "All"));
                        let b = ui.add(egui::Button::new(RichText::new(label).font(fid(12.4, FONT_SEMI)).color(col(BRAND_TXT))).frame(false));
                        if b.on_hover_cursor(CursorIcon::PointingHand).clicked() { reset = true; }
                    });
            });
    }
    if reset {
        app.library_search.clear();
        app.library_filter = LibraryFilter::All;
        app.sort_order = SortOrder::Rank;
    }

    if let Some(id) = toggle_fav {
        if let Some(g) = app.state.find_game_mut(&id) { g.favorite = !g.favorite; app.mark_dirty(); }
    }
    if let Some(id) = launch_id { app.launch_without_mods(&id); }
    else if let Some(id) = open_id { app.navigate(Route::Game(id)); }
}

fn paint_heading(ui: &mut egui::Ui, pal: &ThemePalette, title: &str, count: usize) {
    let dark = pal.text_primary[0] > 128;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    let p = ui.painter();
    let tc = if dark { col(BRAND_TXT) } else { col(pal.text_primary) };
    let tg = p.layout_no_wrap(title.to_owned(), fid(15.5, FONT_BOLD), tc);
    let cg = p.layout_no_wrap(count.to_string(), fid(15.5, FONT_SEMI), col(COUNT_MUTED));
    let y = rect.center().y;
    p.galley(Pos2::new(rect.left(), y - tg.size().y * 0.5), tg.clone(), tc);
    p.galley(Pos2::new(rect.left() + tg.size().x + 7.0, y - cg.size().y * 0.5 + 1.5), cg, col(COUNT_MUTED));
}

/// 88x36 capsule holding the grid/list switch (two 32px discs inside the capsule).
fn view_capsule(ui: &mut egui::Ui, app: &CroxApp, _pal: &ThemePalette, dark: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(88.0, 36.0), Sense::click());
    let p = ui.painter();
    let capsule_bg = if dark { col([35, 38, 44]) } else { col([226, 230, 234]) };
    p.rect_filled(r, 18.0, capsule_bg);
    let active_bg = if dark { col([92, 96, 102]) } else { col([255, 255, 255]) };
    let grid_active = app.library_layout == LibraryLayout::Grid;
    let left_c = Pos2::new(r.left() + 20.0, r.center().y);
    let right_c = Pos2::new(r.right() - 20.0, r.center().y);
    if grid_active { p.circle_filled(right_c, 15.0, active_bg); } else { p.circle_filled(left_c, 15.0, active_bg); }
    let on = col(BRAND_TXT);
    let off = if dark { col([176, 180, 188]) } else { col([110, 114, 122]) };
    // list icon on the left, grid icon on the right (Wand: list | grid).
    let lc = if !grid_active { on } else { off };
    for k in -1..=1 {
        let y = left_c.y + k as f32 * 4.6;
        p.rect_filled(Rect::from_min_size(Pos2::new(left_c.x - 7.0, y - 1.1), Vec2::new(3.0, 2.2)), 0.6, lc);
        p.rect_filled(Rect::from_min_size(Pos2::new(left_c.x - 2.0, y - 1.1), Vec2::new(9.0, 2.2)), 0.6, lc);
    }
    let gc = if grid_active { on } else { off };
    for dx in [-7.0_f32, 0.0] {
        for dy in [-7.0_f32, 0.0] {
            p.rect_filled(Rect::from_min_size(Pos2::new(right_c.x + dx + 0.5, right_c.y + dy + 0.5), Vec2::new(5.6, 5.6)), 1.2, gc);
        }
    }
    let to_grid = resp.clicked() && !grid_active;
    let to_list = resp.clicked() && grid_active;
    if to_grid || to_list { resp.on_hover_cursor(CursorIcon::PointingHand); return true; }
    false
}
