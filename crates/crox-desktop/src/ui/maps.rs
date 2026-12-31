//! Crox Maps 1.6: catálogo de juegos con mapas + explorador cartográfico interactivo.
//! El arte de fondo es cartografía procedural original de Crox (assets/embedded/map_<appid>.jpg);
//! los POIs son datos de demostración deterministas por juego/mapa y los descubrimientos del
//! usuario se guardan en AppState::map_found. Los pines propios siguen en AppState::map_pins.
use crox_core::i18n::tr;
use crox_core::model::{Game, Language, MapPin};
use crox_core::theme::ThemePalette;
use egui::{Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::CroxApp;
use crate::ui::{badge, col, fid, FONT_BOLD, FONT_SEMI};

#[derive(Clone, Copy)]
struct Category {
    key: &'static str,
    es: &'static str,
    en: &'static str,
    base: u32,
    teleport: bool,
    rgb: [u8; 3],
    group: u8, // 0 coleccionables, 1 objetos
}

const CATEGORIES: &[Category] = &[
    Category { key: "key", es: "Llave", en: "Key", base: 20, teleport: true, rgb: [247, 211, 92], group: 0 },
    Category { key: "treasure", es: "Tesoros", en: "Treasures", base: 58, teleport: false, rgb: [190, 232, 86], group: 0 },
    Category { key: "castellan", es: "Castellano", en: "Castellan", base: 6, teleport: false, rgb: [255, 157, 84], group: 0 },
    Category { key: "file", es: "Archivo", en: "Files", base: 27, teleport: false, rgb: [103, 212, 245], group: 0 },
    Category { key: "request", es: "Petición del Mercader", en: "Merchant Request", base: 8, teleport: false, rgb: [244, 136, 208], group: 0 },
    Category { key: "relic", es: "Reliquias", en: "Relics", base: 18, teleport: false, rgb: [184, 156, 255], group: 0 },
    Category { key: "challenge", es: "Desafíos", en: "Challenges", base: 12, teleport: false, rgb: [155, 231, 170], group: 0 },
    Category { key: "ammo", es: "Munición", en: "Ammo", base: 37, teleport: false, rgb: [89, 206, 240], group: 1 },
    Category { key: "loot", es: "Botín", en: "Loot", base: 179, teleport: false, rgb: [126, 190, 255], group: 1 },
    Category { key: "herb", es: "Hierbas", en: "Herbs", base: 25, teleport: false, rgb: [109, 226, 122], group: 1 },
    Category { key: "medicine", es: "Medicina", en: "Medicine", base: 4, teleport: false, rgb: [255, 120, 144], group: 1 },
    Category { key: "trader", es: "Tesoro del Mercader", en: "Merchant Treasure", base: 24, teleport: true, rgb: [255, 196, 107], group: 1 },
    Category { key: "material", es: "Materiales", en: "Materials", base: 20, teleport: false, rgb: [113, 219, 201], group: 1 },
];

struct Poi {
    id: String,
    label: String,
    cat: usize,
    x: f32,
    y: f32,
    teleport: bool,
}

enum Act {
    SetMap(usize),
    ToggleMode(u8),
    ToggleHideAll,
    ToggleCat(String),
    ToggleFound(String),
    SelectPoi(Option<String>),
    SelectPin(Option<String>),
    DeletePin(String),
    Reset,
    CenterSelected,
}

fn appid(game: &Game) -> u32 {
    game.steam_app_id.unwrap_or(0)
}

fn is_wand_map_game(game: &Game) -> bool {
    matches!(appid(game), 3764200 | 2050650 | 2909400 | 2651280 | 1196590 | 2515020 | 1817190 | 1030840)
}

fn map_names(game: &Game) -> Vec<&'static str> {
    match appid(game) {
        2050650 => vec!["Village", "Castillo", "Isla"],
        3764200 => vec!["Raccoon City — Centro", "Raccoon City — Este", "Hospital San Miguel", "Subterráneo", "Laboratorio", "Estación central", "Alcantarillas", "Torre del reloj"],
        2531310 => vec!["Seattle — Día 1", "Seattle — Día 2", "Jackson"],
        3378960 => vec!["Refugio", "Ruinas de la capital", "Dominio"],
        287290 => vec!["Prisión de la isla", "Centro de detención", "Bosque", "Pesquero"],
        2373990 => vec!["Mazmorra inicial", "Puerta roja", "Gremio"],
        2246340 => vec!["Planicies de Windward", "Bosque Scarlet", "Cañón Oilwell", "Ciudad Kunafa"],
        2515020 => vec!["Rosaria", "Sanbreque", "Dhalmekia", "Waloed", "Twinside", "Iron Kingdom"],
        2651280 => vec!["Nueva York — Centro", "Queens", "Brooklyn"],
        1196590 => vec!["Village", "Castillo Dimitrescu", "Casa Beneviento"],
        2909400 => vec!["Grasslands", "Junon", "Costa del Sol", "Corel", "Gongaga", "Cosmo Canyon", "Nibel", "Temple of the Ancients", "Gold Saucer"],
        1030840 => vec!["Lost Heaven — Little Italy", "Chinatown", "Works Quarter"],
        1817190 => vec!["Nueva York — Harlem", "Financial District", "Brooklyn Visions"],
        _ => vec!["Mapa principal", "Zona secundaria", "Área secreta"],
    }
}

fn scale_for(appid: u32) -> f32 {
    if appid == 2050650 { 1.0 } else { 0.52 + ((appid % 9) as f32) * 0.055 }
}

fn cat_count(appid: u32, base: u32) -> usize {
    ((base as f32 * scale_for(appid)).round() as usize).max(1)
}

fn seed(mut x: u64) -> u64 {
    x ^= x >> 12; x ^= x << 25; x ^= x >> 27; x.wrapping_mul(0x2545F4914F6CDD1D)
}

fn next01(state: &mut u64) -> f32 {
    *state = seed(state.wrapping_add(0x9E3779B97F4A7C15));
    ((*state >> 40) as f32) / ((1u64 << 24) as f32)
}

fn build_pois(appid: u32, map_idx: usize) -> Vec<Poi> {
    let mut out = Vec::new();
    let mut rng = (appid as u64).wrapping_mul(0x9E3779B1).wrapping_add((map_idx as u64 + 1) * 0x85EBCA6B);
    for (ci, c) in CATEGORIES.iter().enumerate() {
        let n = cat_count(appid, c.base);
        // Distribución en cúmulos: varios centros por categoría para que el mapa parezca orgánico.
        let clusters: Vec<(f32, f32)> = (0..5).map(|_| (0.10 + next01(&mut rng) * 0.80, 0.10 + next01(&mut rng) * 0.78)).collect();
        let terrain = matches!(appid, 2050650 | 1196590 | 2531310 | 2246340 | 2515020 | 2909400 | 3378960 | 287290);
        for i in 0..n {
            let (mut x, mut y) = if i % 3 == 0 {
                (0.06 + next01(&mut rng) * 0.88, 0.06 + next01(&mut rng) * 0.86)
            } else {
                let (cx, cy) = clusters[i % clusters.len()];
                let ang = next01(&mut rng) * std::f32::consts::TAU;
                let rad = next01(&mut rng).powf(0.7) * 0.15;
                (cx + ang.cos() * rad, cy + ang.sin() * rad * 0.72)
            };
            // En mapas de terreno, desplaza pins fuera del "agua" central (aprox. 0.61..0.80 x 0.35..0.66).
            if terrain && x > 0.57 && x < 0.83 && y > 0.30 && y < 0.70 {
                if x < 0.70 { x = 0.54 - (x - 0.57) * 1.6; } else { x = 0.85 + (x - 0.80) * 1.1; }
            }
            x = x.clamp(0.03, 0.97); y = y.clamp(0.04, 0.96);
            let teleport = c.teleport && (i % 2 == 0 || c.key == "key");
            out.push(Poi {
                id: format!("m-{appid}-{map_idx}-{}-{i}", c.key),
                label: format!("{} #{}", tr(Language::Es, c.es, c.en), i + 1),
                cat: ci, x, y, teleport,
            });
        }
    }
    out
}

fn chip(ui: &mut Ui, p: &ThemePalette, label: &str, active: bool) -> bool {
    let fill = if active { Color32::from_rgb(228, 232, 238) } else { col(p.surface_alt) };
    let fg = if active { Color32::from_rgb(20, 22, 26) } else { col(p.text_primary) };
    ui.add(egui::Button::new(RichText::new(label).font(fid(12.2, FONT_BOLD)).color(fg)).fill(fill).stroke(Stroke::new(1.0_f32, if active { Color32::TRANSPARENT } else { col(p.border) })).corner_radius(CornerRadius::same(15)).min_size(Vec2::new(0.0, 30.0))).clicked()
}

fn paint_cover(ui: &Ui, tid: Option<egui::TextureId>, rect: Rect, radius: f32) {
    if let Some(tid) = tid {
        egui::Image::new(egui::load::SizedTexture::new(tid, rect.size())).fit_to_exact_size(rect.size()).corner_radius(CornerRadius::same(radius as u8)).paint_at(ui, rect);
    } else {
        ui.painter().rect_filled(rect, radius, Color32::from_rgb(46, 54, 72));
    }
}

fn star_button(ui: &mut Ui, center: Pos2, favorite: bool, accent: Color32) -> bool {
    let rect = Rect::from_center_size(center, Vec2::splat(30.0));
    let resp = ui.interact(rect, ui.make_persistent_id(("crox_map_star", center.x as i32, center.y as i32)), Sense::click());
    let color = if favorite { accent } else { Color32::from_rgb(214, 222, 236) };
    let fill = if resp.hovered() { Color32::from_rgba_unmultiplied(10, 14, 22, 220) } else { Color32::from_rgba_unmultiplied(10, 14, 22, 150) };
    ui.painter().circle_filled(center, 15.0, fill);
    ui.painter().text(center, Align2::CENTER_CENTER, if favorite { "★" } else { "☆" }, FontId::proportional(20.0), color);
    if resp.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    resp.clicked()
}

pub fn render(app: &mut CroxApp, ui: &mut Ui) {
    if app.map_explorer && app.selected_map_game.cfg_is_usable(app) {
        render_explorer(app, ui);
    } else {
        app.map_explorer = false;
        render_gallery(app, ui);
    }
}

trait CfgGame {
    fn cfg_is_usable(&self, app: &CroxApp) -> bool;
}
impl CfgGame for String {
    fn cfg_is_usable(&self, app: &CroxApp) -> bool {
        !self.is_empty() && app.state.find_game(self).is_some()
    }
}

fn map_view_toggle(ui: &mut Ui, p: &ThemePalette, active: bool, grid: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(36.0, 36.0), Sense::click());
    let painter = ui.painter();
    if active { painter.circle_filled(r.center(), 18.0, col(p.surface_hover)); }
    let c = if active { col(p.text_primary) } else { col(p.text_muted) };
    if grid { for dx in [-7.0_f32, 1.0] { for dy in [-7.0_f32, 1.0] { painter.rect_filled(Rect::from_min_size(r.center() + Vec2::new(dx, dy), Vec2::new(6.0, 6.0)), 1.5, c); } } }
    else { for k in -1..=1 { let y = r.center().y + k as f32 * 6.0; painter.rect_filled(Rect::from_min_size(Pos2::new(r.center().x - 8.0, y - 1.3), Vec2::new(16.0, 2.6)), 1.0, c); } }
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn render_gallery(app: &mut CroxApp, ui: &mut Ui) {
    let p = app.palette();
    let lang = app.lang();
    let acts: Vec<Act> = Vec::new();
    let avail = ui.available_width();

    ui.horizontal(|ui| {
        ui.label(RichText::new("Mapas").font(fid(28.0, FONT_BOLD)).color(col(p.text_primary)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if map_view_toggle(ui, &p, app.map_gallery_list, false) { app.map_gallery_list = true; }
            ui.add_space(2.0);
            if map_view_toggle(ui, &p, !app.map_gallery_list, true) { app.map_gallery_list = false; }
        });
    });
    ui.add_space(10.0);

    // Barra de búsqueda + botón Ir.
    let mut search_changed = false;
    ui.horizontal(|ui| {
        let resp = ui.add(
            egui::TextEdit::singleline(&mut app.map_gallery_search)
                .hint_text(tr(lang, "Buscar", "Search"))
                .font(fid(13.5, FONT_SEMI))
                .desired_width(360.0_f32.min((avail - 80.0).max(140.0)))
                .margin(egui::Margin::symmetric(14, 9)),
        );
        search_changed = resp.changed();
        if chip(ui, &p, tr(lang, "Ir", "Go"), false) { search_changed = true; }
    });
    ui.add_space(10.0);

    // Filtros y orden.
    ui.horizontal_wrapped(|ui| {
        for (i, label) in [
            tr(lang, "Todos", "All"), tr(lang, "Favoritos", "Favorites"), tr(lang, "Teletransportación", "Teleport"), tr(lang, "Posición en vivo", "Live position"),
        ].iter().enumerate() {
            let prefixes = ["", "★ ", "⚡ ", ""];
            let text = format!("{}{}", prefixes[i], label);
            if chip(ui, &p, &text, app.map_gallery_filter == i as u8) && !search_changed {
                app.map_gallery_filter = i as u8;
            }
        }
        ui.add_space(10.0);
        ui.label(RichText::new(tr(lang, "Ordenar por", "Sort by")).font(fid(11.5, FONT_SEMI)).color(col(p.text_muted)));
        for (i, label) in [tr(lang, "Populares", "Popular"), tr(lang, "Jugado recientemente", "Recently played"), tr(lang, "A-Z", "A-Z")].iter().enumerate() {
            if chip(ui, &p, label, app.map_gallery_sort == i as u8) { app.map_gallery_sort = i as u8; }
        }
    });
    ui.add_space(16.0);

    // Colección filtrada.
    let q = app.map_gallery_search.trim().to_lowercase();
    let filter = app.map_gallery_filter;
    let mut games: Vec<Game> = app.state.games.iter().filter(|g| g.features.map && is_wand_map_game(g)).cloned().collect();
    let extras: Vec<Game> = if q.is_empty() && filter == 0 { app.state.games.iter().filter(|g| g.features.map && !is_wand_map_game(g)).cloned().collect() } else { Vec::new() };
    let running_procs = app.processes.clone();
    games.retain(|g| {
        let text_ok = q.is_empty() || g.title.to_lowercase().contains(&q) || g.genre.to_lowercase().contains(&q);
        let filter_ok = match filter {
            1 => g.favorite,
            2 => g.features.teleport,
            3 => crox_process::find_running_by_name(&running_procs, &g.exe_name).is_some(),
            _ => true,
        };
        text_ok && filter_ok
    });
    match app.map_gallery_sort {
        1 => games.sort_by(|a, b| b.total_play_minutes.cmp(&a.total_play_minutes).then_with(|| a.title.cmp(&b.title))),
        2 => games.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase())),
        _ => { let wanted = [3764200u32, 2050650, 2909400, 2651280, 1196590, 2515020, 1817190, 1030840]; games.sort_by_key(|g| wanted.iter().position(|x| Some(*x) == g.steam_app_id).unwrap_or(99)); }
    }
    let label = if filter == 1 { tr(lang, "Favoritos", "Favorites") } else { tr(lang, "Mis juegos", "My games") };
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{}  {}", label, games.len())).font(fid(16.0, FONT_BOLD)).color(col(p.text_primary)));
    });
    ui.add_space(8.0);

    if games.is_empty() {
        egui::Frame::new().fill(col(p.surface)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(16)).inner_margin(egui::Margin::symmetric(22, 28)).show(ui, |ui| {
            ui.set_width(avail - 44.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(tr(lang, "No hay mapas que coincidan con este filtro.", "No maps match this filter.")).font(fid(15.0, FONT_BOLD)).color(col(p.text_primary)));
                ui.add_space(4.0);
                ui.label(RichText::new(tr(lang, "Prueba con «Todos» o cambia la búsqueda.", "Try “All” or change the search.")).font(fid(12.0, FONT_SEMI)).color(col(p.text_muted)));
            });
        });
        return;
    }

    let gap = 18.0_f32;
    let cols = if avail < 700.0 { 1 } else { 2 };
    let card_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(220.0);
    let mut fav_toggle: Option<(String, bool)> = None;
    let mut open_game: Option<String> = None;

    if app.map_gallery_list {
        for g in &games {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail, 78.0), Sense::click());
            let painter = ui.painter_at(rect);
            let hovered = resp.hovered();
            painter.rect_filled(rect, 14.0, if hovered { col(p.surface_hover) } else { col(p.surface) });
            painter.rect_stroke(rect, 14.0, Stroke::new(1.0_f32, col(p.border)), egui::StrokeKind::Inside);
            let aid = appid(g);
            paint_cover(ui, app.art.map_bg(aid), Rect::from_min_size(rect.min + Vec2::new(12.0, 10.0), Vec2::new(116.0, 58.0)), 10.0);
            painter.text(Pos2::new(rect.left() + 144.0, rect.center().y - 9.0), Align2::LEFT_CENTER, &g.title, fid(16.0, FONT_BOLD), col(p.text_primary));
            painter.text(Pos2::new(rect.left() + 144.0, rect.center().y + 12.0), Align2::LEFT_CENTER, format!("{} mapas  ·  {} pines base", map_names(g).len(), cat_count(aid, 0) * 0 + build_pois(aid, 0).len()), fid(11.2, FONT_SEMI), col(p.text_muted));
            let star_c = Pos2::new(rect.right() - 28.0, rect.center().y);
            if star_button(ui, star_c, g.favorite, col(p.accent)) {
                fav_toggle = Some((g.id.clone(), !g.favorite));
            } else if resp.clicked() {
                open_game = Some(g.id.clone());
            }
            ui.add_space(8.0);
        }
    } else {
        let mut idx = 0usize;
        while idx < games.len() {
            ui.horizontal_top(|ui| {
                for j in 0..cols {
                    let gi = idx + j;
                    if gi >= games.len() { break; }
                    let g = &games[gi];
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(card_w, 216.0), Sense::click());
                    let painter = ui.painter_at(rect);
                    let hovered = resp.hovered();
                    let aid = appid(g);
                    let tex = app.art.map_bg(aid);
                    if let Some(tid) = tex {
                        egui::Image::new(egui::load::SizedTexture::new(tid, rect.size())).fit_to_exact_size(rect.size()).corner_radius(CornerRadius::same(14)).paint_at(ui, rect);
                    } else {
                        painter.rect_filled(rect, 14.0, Color32::from_rgb(20, 28, 40));
                    }
                    // Degradado inferior para legibilidad.
                    for k in 0..16 {
                        let t = k as f32 / 15.0;
                        let y0 = rect.bottom() - 118.0 + 118.0 * t;
                        painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), y0), Pos2::new(rect.right(), rect.bottom())), 0.0, Color32::from_rgba_unmultiplied(6, 9, 14, (t * 210.0) as u8));
                    }
                    painter.rect_stroke(rect, 14.0, Stroke::new(if hovered { 1.8_f32 } else { 1.0_f32 }, if hovered { col(p.accent) } else { Color32::from_white_alpha(38) }), egui::StrokeKind::Inside);
                    // Badge "N MAPAS"
                    let n_maps = map_names(g).len();
                    let badge_text = format!("{} MAPAS", n_maps);
                    let bw = 54.0 + badge_text.len() as f32 * 1.4;
                    let brect = Rect::from_min_size(rect.min + Vec2::new(14.0, 14.0), Vec2::new(bw, 24.0));
                    painter.rect_filled(brect, 6.0, Color32::from_rgb(236, 241, 248));
                    painter.text(brect.center(), Align2::CENTER_CENTER, badge_text, fid(10.2, FONT_BOLD), Color32::from_rgb(16, 20, 26));
                    // Cover + título
                    let cover = g.steam_app_id.and_then(|a| app.art.cover(a)).or_else(|| g.steam_app_id.and_then(|a| app.art.icon(a)));
                    let _ = lang;
                    paint_cover(ui, cover, Rect::from_min_size(Pos2::new(rect.left() + 14.0, rect.bottom() - 66.0), Vec2::new(34.0, 50.0)), 5.0);
                    painter.text(Pos2::new(rect.left() + 58.0, rect.bottom() - 37.0), Align2::LEFT_CENTER, &g.title, fid(17.0, FONT_BOLD), Color32::WHITE);
                    let star_c = Pos2::new(rect.right() - 28.0, rect.bottom() - 28.0);
                    if star_button(ui, star_c, g.favorite, col(p.accent)) {
                        fav_toggle = Some((g.id.clone(), !g.favorite));
                    } else if resp.clicked() {
                        open_game = Some(g.id.clone());
                    }
                    if j + 1 < cols && gi + 1 < games.len() { ui.add_space(gap); }
                }
            });
            ui.add_space(gap);
            idx += cols;
        }
    }
    let _ = search_changed;
    let mut extra_open: Option<String> = None;
    if !extras.is_empty() {
        ui.add_space(6.0);
        ui.label(RichText::new(format!("{}  {}", tr(lang, "Todos", "All"), app.state.games.iter().filter(|g| g.features.map).count())).font(fid(16.0, FONT_BOLD)).color(col(p.text_primary)));
        ui.add_space(8.0);
        let mut idx = 0usize;
        while idx < extras.len() {
            ui.horizontal_top(|ui| {
                for j in 0..cols {
                    let gi = idx + j;
                    if gi >= extras.len() { break; }
                    let g = &extras[gi];
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(card_w, 216.0), Sense::click());
                    let painter = ui.painter_at(rect);
                    let aid = appid(g);
                    let tex = app.art.map_bg(aid);
                    if let Some(tid) = tex { egui::Image::new(egui::load::SizedTexture::new(tid, rect.size())).fit_to_exact_size(rect.size()).corner_radius(CornerRadius::same(14)).paint_at(ui, rect); } else { painter.rect_filled(rect, 14.0, Color32::from_rgb(20, 28, 40)); }
                    for k in 0..16 { let t = k as f32 / 15.0; let y0 = rect.bottom() - 118.0 + 118.0 * t; painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), y0), Pos2::new(rect.right(), rect.bottom())), 0.0, Color32::from_rgba_unmultiplied(6, 9, 14, (t * 210.0) as u8)); }
                    painter.rect_stroke(rect, 14.0, Stroke::new(1.0_f32, Color32::from_white_alpha(38)), egui::StrokeKind::Inside);
                    let badge_text = format!("{} MAPAS", map_names(g).len());
                    let bw = 54.0 + badge_text.len() as f32 * 1.4;
                    let brect = Rect::from_min_size(rect.min + Vec2::new(14.0, 14.0), Vec2::new(bw, 24.0));
                    painter.rect_filled(brect, 6.0, Color32::from_rgb(236, 241, 248));
                    painter.text(brect.center(), Align2::CENTER_CENTER, badge_text, fid(10.2, FONT_BOLD), Color32::from_rgb(16, 20, 26));
                    let cover = g.steam_app_id.and_then(|a| app.art.cover(a)).or_else(|| g.steam_app_id.and_then(|a| app.art.icon(a)));
                    paint_cover(ui, cover, Rect::from_min_size(Pos2::new(rect.left() + 14.0, rect.bottom() - 66.0), Vec2::new(34.0, 50.0)), 5.0);
                    painter.text(Pos2::new(rect.left() + 58.0, rect.bottom() - 37.0), Align2::LEFT_CENTER, &g.title, fid(17.0, FONT_BOLD), Color32::WHITE);
                    let star_c = Pos2::new(rect.right() - 28.0, rect.bottom() - 28.0);
                    if star_button(ui, star_c, g.favorite, col(p.accent)) { fav_toggle = Some((g.id.clone(), !g.favorite)); } else if resp.clicked() { extra_open = Some(g.id.clone()); }
                    if j + 1 < cols && gi + 1 < extras.len() { ui.add_space(gap); }
                }
            });
            ui.add_space(gap);
            idx += cols;
        }
    }
    if let Some(id) = extra_open { open_game = Some(id); }

    if let Some(id) = open_game {
        app.selected_map_game = id;
        app.map_explorer = true;
        app.map_search.clear();
        app.map_zoom = 1.0;
        app.map_pan = Vec2::ZERO;
        app.map_mode_filter = 0;
        app.map_hide_all = false;
        app.map_selected_map = 0;
        app.map_hidden_cats.clear();
        app.map_selected_poi = None;
        app.selected_pin_id = None;
    }
    if let Some((id, fav)) = fav_toggle {
        if let Some(g) = app.state.find_game_mut(&id) { g.favorite = fav; app.mark_dirty(); }
    }
    let _ = acts;
}

fn paint_pin(painter: &egui::Painter, pos: Pos2, rgb: [u8; 3], radius: f32, found: bool, selected: bool, teleport: bool) {
    let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
    let fill = if found { Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 70) } else { c };
    if teleport {
        let r = radius * 1.1;
        let pts = vec![pos + Vec2::new(0.0, -r - 1.5), pos + Vec2::new(r, 0.0), pos + Vec2::new(0.0, r + 1.5), pos + Vec2::new(-r, 0.0)];
        painter.add(egui::Shape::convex_polygon(pts, fill, Stroke::new(1.3_f32, Color32::from_rgb(16, 20, 28))));
        painter.circle_filled(pos, radius * 0.32, Color32::from_rgba_unmultiplied(16, 20, 28, if found { 130 } else { 220 }));
    } else {
        painter.circle_filled(pos + Vec2::new(0.0, 1.4), radius + 1.2, Color32::from_rgba_unmultiplied(4, 8, 14, 140));
        painter.circle_filled(pos, radius + 1.0, Color32::from_rgb(16, 20, 28));
        painter.circle_filled(pos, radius, fill);
        painter.circle_filled(pos, radius * 0.34, Color32::from_rgba_unmultiplied(255, 255, 255, if found { 90 } else { 215 }));
    }
    if selected {
        painter.circle_stroke(pos, radius + 6.0, Stroke::new(2.2_f32, Color32::WHITE));
        painter.circle_stroke(pos, radius + 9.0, Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 100)));
    }
}

fn checkbox_row(ui: &mut Ui, p: &ThemePalette, checked: bool, label: &str, count: usize, dot: Color32, small: bool) -> bool {
    let desired = Vec2::new(ui.available_width(), if small { 26.0 } else { 30.0 });
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter_at(rect);
    if hovered { painter.rect_filled(rect.shrink2(Vec2::new(2.0, 1.0)), 6.0, col(p.surface_hover)); }
    let box_rect = Rect::from_center_size(Pos2::new(rect.left() + 10.0, rect.center().y), Vec2::splat(14.0));
    let bg = if checked { dot } else { Color32::TRANSPARENT };
    painter.rect_filled(box_rect, 3.0, bg);
    painter.rect_stroke(box_rect, 3.0, Stroke::new(1.2_f32, if checked { dot } else { col(p.text_muted) }), egui::StrokeKind::Inside);
    if checked {
        painter.line_segment([Pos2::new(box_rect.left() + 3.0, box_rect.center().y), Pos2::new(box_rect.left() + 6.0, box_rect.bottom() - 3.5)], Stroke::new(1.8_f32, Color32::from_rgb(12, 16, 22)));
        painter.line_segment([Pos2::new(box_rect.left() + 6.0, box_rect.bottom() - 3.5), Pos2::new(box_rect.right() - 2.6, box_rect.top() + 3.2)], Stroke::new(1.8_f32, Color32::from_rgb(12, 16, 22)));
    }
    painter.text(Pos2::new(rect.left() + 27.0, rect.center().y), Align2::LEFT_CENTER, label, fid(if small { 11.4 } else { 12.2 }, FONT_SEMI), col(p.text_primary));
    painter.text(Pos2::new(rect.right() - 6.0, rect.center().y), Align2::RIGHT_CENTER, count.to_string(), fid(11.5, FONT_BOLD), col(p.text_primary));
    if hovered { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    resp.clicked()
}

fn section_caption(ui: &mut Ui, text: &str, p: &ThemePalette) {
    ui.add_space(8.0);
    ui.label(RichText::new(text).font(fid(10.1, FONT_BOLD)).color(col(p.text_muted)));
    ui.add_space(2.0);
}

fn render_explorer(app: &mut CroxApp, ui: &mut Ui) {
    let p = app.palette();
    let lang = app.lang();
    let game = match app.state.find_game(&app.selected_map_game).cloned() { Some(g) => g, None => { app.map_explorer = false; return; } };
    let aid = appid(&game);
    let maps = map_names(&game);
    let selected_map = app.map_selected_map.min(maps.len().saturating_sub(1));
    let pois = build_pois(aid, selected_map);
    let total = pois.len();
    let found_count = pois.iter().filter(|po| app.state.map_found.contains(&po.id)).count();
    let saved_pins: Vec<MapPin> = app.state.map_pins.iter().filter(|pin| pin.game_id == game.id).cloned().collect();
    let mut acts: Vec<Act> = Vec::new();
    let mut search_buf = app.map_search.clone();
    let hidden_cats = app.map_hidden_cats.clone();
    let hide_all = app.map_hide_all;
    let mode = app.map_mode_filter;
    let hidden_count = CATEGORIES.iter().filter(|c| hidden_cats.contains(c.key)).count();
    let avail_w = ui.available_width();
    let screen_h = ui.ctx().screen_rect().height();
    let narrow = avail_w < 890.0;
    let map_h = if narrow { 400.0_f32 } else { (screen_h - 238.0).clamp(500.0, 650.0) };
    let ctrl_w = if narrow { avail_w } else { 304.0_f32 };

    // Cabecera.
    let mut go_back = false;
    ui.horizontal(|ui| {
        if chip(ui, &p, tr(lang, "← Volver a Mapas", "← Back to Maps"), false) { go_back = true; }
        ui.add_space(6.0);
        ui.label(RichText::new(&game.title).font(fid(19.0, FONT_BOLD)).color(col(p.text_primary)));
        if game.steam_app_id.is_some() { badge(ui, "EXPLORADOR", col(p.accent_soft), col(p.accent)); }
    });
    if go_back { app.map_explorer = false; return; }
    ui.add_space(10.0);

    macro_rules! controls_ui { () => { |app: &mut CroxApp, ui: &mut Ui| {
        let frame = egui::Frame::new().fill(col(p.surface)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(16)).inner_margin(egui::Margin::same(12));
        frame.show(ui, |ui| {
            ui.set_width(ctrl_w - 24.0);
            ui.set_max_width(ctrl_w - 24.0);
            egui::ScrollArea::vertical().id_salt("crox_map_ctrl_scroll").max_width(ctrl_w - 24.0).max_height(if narrow { 340.0_f32 } else { map_h - 24.0 }).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(ctrl_w - 24.0);
                ui.set_max_width(ctrl_w - 24.0);
                // Cabecera de la ficha del mapa.
                ui.horizontal(|ui| {
                    let cover = game.steam_app_id.and_then(|a| app.art.cover(a)).or_else(|| game.steam_app_id.and_then(|a| app.art.icon(a)));
                    let (r, _) = ui.allocate_exact_size(Vec2::new(34.0, 46.0), Sense::hover());
                    paint_cover(ui, cover, r, 5.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(tr(lang, "Mapa del juego", "Game map")).font(fid(10.0, FONT_BOLD)).color(col(p.text_muted)));
                        ui.add(egui::Label::new(RichText::new(&game.title).font(fid(14.5, FONT_BOLD)).color(col(p.text_primary))).truncate());
                    });
                });
                ui.add_space(8.0);
                let search = ui.add(
                    egui::TextEdit::singleline(&mut search_buf)
                        .hint_text(tr(lang, "🔍  Search · buscar pines", "🔍  Search markers"))
                        .font(fid(12.0, FONT_SEMI))
                        .desired_width(ui.available_width())
                        .margin(egui::Margin::symmetric(12, 8)),
                );
                let _ = search;
                ui.add_space(10.0);
                // Progreso de descubrimiento.
                egui::Frame::new().fill(col(p.surface_alt)).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("◆  {}", tr(lang, "PROGRESO DE DESCUBRIMIENTO", "DISCOVERY PROGRESS"))).font(fid(10.2, FONT_BOLD)).color(col(p.accent)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} / {}", found_count, total)).font(fid(12.5, FONT_BOLD)).color(col(p.text_primary)));
                        });
                    });
                    ui.add_space(6.0);
                    let (br, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
                    ui.painter().rect_filled(br, 3.0, col(p.surface_hover));
                    let frac = if total > 0 { found_count as f32 / total as f32 } else { 0.0 };
                    if frac > 0.0 {
                        let fill = Rect::from_min_size(br.min, Vec2::new((br.width() * frac).max(6.0), br.height()));
                        ui.painter().rect_filled(fill, 3.0, col(p.accent));
                    }
                });
                ui.add_space(8.0);
                // Selector de mapa.
                egui::Frame::new().fill(col(p.surface_alt)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(10)).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ComboBox::from_id_salt("crox_maps_selector")
                        .selected_text(RichText::new(format!("{}  ·  {}", tr(lang, "ELEGIR MAPA", "CHOOSE MAP"), maps[selected_map])).font(fid(12.2, FONT_BOLD)).color(col(p.text_primary)))
                        .width(ui.available_width() - 4.0)
                        .show_ui(ui, |ui| {
                            for (i, name) in maps.iter().enumerate() {
                                if ui.selectable_label(i == selected_map, *name).clicked() { acts.push(Act::SetMap(i)); }
                            }
                        });
                });
                ui.add_space(8.0);
                // Modos de visualización.
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 12.0) / 3.0;
                    for (i, (icon, txt)) in [("◌", tr(lang, "OCULTAR", "HIDE")), ("⚡", tr(lang, "TELETRANSP.", "TELEPORT")), ("◉", tr(lang, "NO ENCONTR.", "NOT FOUND"))].iter().enumerate() {
                        let active = match i { 0 => hide_all, 1 => mode == 1 && !hide_all, _ => mode == 2 && !hide_all };
                        let fill = if active { col(p.accent_soft) } else { col(p.surface_alt) };
                        let b = egui::Button::new(RichText::new(format!("{}\n{}", icon, txt)).font(fid(8.6, FONT_BOLD)).color(if active { col(p.accent) } else { col(p.text_muted) })).fill(fill).stroke(Stroke::new(1.0_f32, if active { col(p.accent) } else { col(p.border) })).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(w, 46.0));
                        if ui.add(b).clicked() {
                            match i { 0 => acts.push(Act::ToggleHideAll), 1 => acts.push(Act::ToggleMode(1)), _ => acts.push(Act::ToggleMode(2)) }
                        }
                    }
                });
                ui.add_space(8.0);
                // Listas de verificación.
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr(lang, "Listas de verificación", "Checklists")).font(fid(12.6, FONT_BOLD)).color(col(p.text_primary)));
                    ui.label(RichText::new("100%").font(fid(12.0, FONT_BOLD)).color(col(p.text_muted)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        badge(ui, "NUEVO", col(p.surface_alt), col(p.text_muted));
                    });
                });
                ui.add_space(2.0);
                if hidden_count > 0 {
                    ui.label(RichText::new(format!("{} categorías ocultas", hidden_count)).font(fid(10.5, FONT_SEMI)).color(col(p.text_muted)));
                }
                // Mis pines.
                section_caption(ui, tr(lang, "MY PINS", "MY PINS"), &p);
                let pins_checked = !hidden_cats.contains("__pins");
                if checkbox_row(ui, &p, pins_checked, tr(lang, "Mis pines", "My pins"), saved_pins.len(), col(p.accent), false) {
                    acts.push(Act::ToggleCat("__pins".into()));
                }
                section_caption(ui, tr(lang, "COLECCIONABLES", "COLLECTIBLES"), &p);
                for c in CATEGORIES.iter().filter(|c| c.group == 0) {
                    let n = cat_count(aid, c.base);
                    let checked = !hidden_cats.contains(c.key);
                    if checkbox_row(ui, &p, checked, tr(lang, c.es, c.en), n, Color32::from_rgb(c.rgb[0], c.rgb[1], c.rgb[2]), false) {
                        acts.push(Act::ToggleCat(c.key.into()));
                    }
                }
                section_caption(ui, tr(lang, "OBJETOS", "OBJECTS"), &p);
                for c in CATEGORIES.iter().filter(|c| c.group == 1) {
                    let n = cat_count(aid, c.base);
                    let checked = !hidden_cats.contains(c.key);
                    if checkbox_row(ui, &p, checked, tr(lang, c.es, c.en), n, Color32::from_rgb(c.rgb[0], c.rgb[1], c.rgb[2]), false) {
                        acts.push(Act::ToggleCat(c.key.into()));
                    }
                }
                // Pin seleccionado (POI).
                if let Some(sel) = &app.map_selected_poi {
                    if let Some(poi) = pois.iter().find(|po| &po.id == sel) {
                        let c = CATEGORIES[poi.cat];
                        let is_found = app.state.map_found.contains(&poi.id);
                        ui.add_space(10.0);
                        egui::Frame::new().fill(col(p.surface_alt)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("●").font(fid(13.0, FONT_BOLD)).color(Color32::from_rgb(c.rgb[0], c.rgb[1], c.rgb[2])));
                                ui.label(RichText::new(&poi.label).font(fid(12.8, FONT_BOLD)).color(col(p.text_primary)));
                            });
                            ui.label(RichText::new(format!("{} · {:.0} %, {:.0} %", tr(lang, c.es, c.en), poi.x * 100.0, poi.y * 100.0)).font(fid(10.8, FONT_SEMI)).color(col(p.text_muted)));
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if chip(ui, &p, tr(lang, "◎ Centrar", "◎ Center"), false) { acts.push(Act::CenterSelected); }
                                if chip(ui, &p, if is_found { tr(lang, "✓ Encontrado", "✓ Found") } else { tr(lang, "+ Marcar encontrado", "+ Mark found") }, is_found) {
                                    acts.push(Act::ToggleFound(poi.id.clone()));
                                }
                            });
                        });
                    }
                }
                // Mis pines guardados (lista breve).
                if !saved_pins.is_empty() && !hidden_cats.contains("__pins") {
                    ui.add_space(8.0);
                    for pin in &saved_pins {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("◆").font(fid(10.0, FONT_BOLD)).color(col(p.accent)));
                            ui.label(RichText::new(&pin.label).font(fid(11.0, FONT_SEMI)).color(col(p.text_primary)));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.add(egui::Button::new(RichText::new("🗑").size(10.0)).frame(false)).clicked() { acts.push(Act::DeletePin(pin.id.clone())); }
                            });
                        });
                    }
                }
            });
        });
    } }; }

    let mut zoom = app.map_zoom;
    let mut pan = app.map_pan;
    let mut view_delta: f32 = 1.0;

    macro_rules! map_ui { () => { |app: &mut CroxApp, ui: &mut Ui, w: f32, h: f32| {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 16.0, Color32::from_rgb(10, 14, 20));
        let img_rect = Rect::from_center_size(rect.center() + pan, Vec2::new(w * zoom, h * zoom));
        if let Some(tid) = app.art.map_bg(aid) {
            painter.image(tid, img_rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        } else {
            painter.rect_filled(img_rect, 0.0, Color32::from_rgb(18, 30, 34));
            for ix in 0..12 { for iy in 0..7 {
                let r = Rect::from_min_size(Pos2::new(img_rect.left() + img_rect.width() * ix as f32 / 12.0 + 8.0, img_rect.top() + img_rect.height() * iy as f32 / 7.0 + 8.0), Vec2::new(img_rect.width() / 12.0 - 16.0, img_rect.height() / 7.0 - 16.0));
                if r.intersects(rect) { painter.rect_filled(r, 4.0, Color32::from_rgb(34, 52, 54)); }
            }}
        }
        // Viñeta superior e inferior para HUD legible.
        for k in 0..10 {
            let a = (70 - k * 6) as u8;
            painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), rect.top() + k as f32 * 5.0), Pos2::new(rect.right(), rect.top() + (k + 1) as f32 * 5.0)), 0.0, Color32::from_black_alpha(a));
            painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - (k + 1) as f32 * 6.0), Pos2::new(rect.right(), rect.bottom() - k as f32 * 6.0)), 0.0, Color32::from_black_alpha(a + 20));
        }
        // Interacción de cámara.
        if resp.dragged() { pan += resp.drag_delta(); pan.x = pan.x.clamp(-w * zoom, w * zoom); pan.y = pan.y.clamp(-h * zoom, h * zoom); }
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.01 {
                let old = zoom;
                zoom = (zoom * (1.0 + scroll * 0.0017)).clamp(1.0, 4.5);
                if (zoom - old).abs() > 0.0001 {
                    // Mantener el punto bajo el cursor estable al hacer zoom con rueda.
                    let anchor = ui.input(|i| i.pointer.hover_pos()).unwrap_or(rect.center()) - rect.center();
                    let f = zoom / old;
                    pan = anchor - (anchor - pan) * f;
                }
            }
        }
        // Calcular y pintar POIs visibles.
        let q = search_buf.trim().to_lowercase();
        let origin = rect.center() + pan;
        let w2s = |x: f32, y: f32| -> Pos2 { Pos2::new(origin.x + (x - 0.5) * w * zoom, origin.y + (y - 0.5) * h * zoom) };
        let mut hit: Vec<(Pos2, String, bool)> = Vec::new();
        let mut visible_pois = 0usize;
        if !hide_all && !hidden_cats.contains("__pins") || !hide_all {
            for poi in &pois {
                let c = &CATEGORIES[poi.cat];
                if hide_all || hidden_cats.contains(c.key) { continue; }
                let is_found = app.state.map_found.contains(&poi.id);
                if mode == 1 && !poi.teleport { continue; }
                if mode == 2 && is_found { continue; }
                if !q.is_empty() {
                    let hay_es = c.es.to_lowercase(); let hay_en = c.en.to_lowercase(); let hay_label = poi.label.to_lowercase();
                    if !hay_es.contains(&q) && !hay_en.contains(&q) && !hay_label.contains(&q) { continue; }
                }
                let pos = w2s(poi.x, poi.y);
                if !rect.contains(pos) { continue; }
                visible_pois += 1;
                let selected = app.map_selected_poi.as_deref() == Some(poi.id.as_str());
                let r = (6.3 + (zoom - 1.0) * 1.15).min(10.0);
                paint_pin(&painter, pos, c.rgb, r, is_found, selected, poi.teleport);
                hit.push((pos, poi.id.clone(), false));
            }
        }
        // Mis pines guardados.
        if !hide_all && !hidden_cats.contains("__pins") {
            for pin in &saved_pins {
                let pos = w2s(pin.x, pin.y);
                if !rect.contains(pos) { continue; }
                let selected = app.selected_pin_id.as_deref() == Some(pin.id.as_str());
                paint_pin(&painter, pos, p.accent, 7.0, false, selected, false);
                hit.push((pos, format!("userpin:{}", pin.id), true));
            }
        }
        // Clic en un pin (el más cercano en 15 px) o vacío para deseleccionar.
        if resp.clicked() {
            if let Some(ptr) = resp.interact_pointer_pos() {
                let mut best: Option<(f32, String, bool)> = None;
                for (pos, id, user) in &hit {
                    let d = pos.distance(ptr);
                    if d <= 15.0 && best.as_ref().map(|b| d < b.0).unwrap_or(true) { best = Some((d, id.clone(), *user)); }
                }
                if let Some((_, id, true)) = best {
                    let pid = id.trim_start_matches("userpin:").to_string();
                    acts.push(Act::SelectPin(Some(pid)));
                } else if let Some((_, id, false)) = best {
                    acts.push(Act::SelectPoi(Some(id)));
                } else {
                    acts.push(Act::SelectPoi(None));
                }
            }
        }
        // Etiqueta flotante del pin seleccionado.
        if let Some(sel) = &app.map_selected_poi {
            if let Some(poi) = pois.iter().find(|po| &po.id == sel) {
                let c = &CATEGORIES[poi.cat];
                let pos = w2s(poi.x, poi.y);
                if rect.contains(pos) {
                    let text = format!("{} · {}", poi.label, tr(lang, c.es, c.en));
                    let galley = painter.layout_no_wrap(text, fid(11.2, FONT_BOLD), Color32::WHITE);
                    let tw = galley.size().x;
                    let lrect = Rect::from_min_size(Pos2::new((pos.x - tw / 2.0 - 8.0).clamp(rect.left() + 6.0, rect.right() - tw - 22.0), (pos.y - 40.0).max(rect.top() + 44.0)), Vec2::new(tw + 16.0, 26.0));
                    painter.rect_filled(lrect, 8.0, Color32::from_rgba_unmultiplied(10, 15, 24, 238));
                    painter.rect_stroke(lrect, 8.0, Stroke::new(1.0_f32, Color32::from_rgb(c.rgb[0], c.rgb[1], c.rgb[2])), egui::StrokeKind::Inside);
                    painter.galley(lrect.min + Vec2::new(8.0, 5.0), galley, Color32::WHITE);
                }
            }
        }
        // HUD superior izquierdo.
        let hud1 = format!("MAPA TÁCTICO  ·  {}", maps[selected_map]);
        let hud2 = format!("{}  ·  {} visibles / {} totales", game.title, visible_pois, total);
        let g1 = painter.layout_no_wrap(hud1, fid(10.5, FONT_BOLD), Color32::from_rgb(235, 242, 250));
        let g2 = painter.layout_no_wrap(hud2, fid(10.8, FONT_SEMI), Color32::from_rgb(178, 195, 214));
        let hud_w = g1.size().x.max(g2.size().x) + 24.0;
        let hud_rect = Rect::from_min_size(rect.min + Vec2::new(14.0, 14.0), Vec2::new(hud_w, 46.0));
        painter.rect_filled(hud_rect, 10.0, Color32::from_rgba_unmultiplied(8, 13, 20, 196));
        painter.galley(hud_rect.min + Vec2::new(12.0, 8.0), g1, Color32::WHITE);
        painter.galley(hud_rect.min + Vec2::new(12.0, 25.0), g2, Color32::WHITE);
        // Brújula minimalista arriba a la derecha.
        let cc = Pos2::new(rect.right() - 36.0, rect.top() + 34.0);
        painter.circle_filled(cc, 17.0, Color32::from_rgba_unmultiplied(8, 13, 20, 200));
        painter.circle_stroke(cc, 17.0, Stroke::new(1.0_f32, Color32::from_white_alpha(70)));
        painter.text(cc + Vec2::new(0.0, -8.5), Align2::CENTER_CENTER, "N", fid(9.0, FONT_BOLD), col(p.accent));
        painter.line_segment([cc + Vec2::new(0.0, -2.0), cc + Vec2::new(-3.2, 7.0)], Stroke::new(1.4_f32, Color32::from_rgb(240, 246, 252)));
        painter.line_segment([cc + Vec2::new(0.0, -2.0), cc + Vec2::new(3.2, 7.0)], Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(240, 246, 252, 120)));
        // Botones flotantes zoom + / − / reset.
        let bx = rect.right() - 30.0;
        let by = rect.bottom() - 32.0;
        for (i, (icon, act)) in [("+", 1), ("−", 2), ("◎", 3)].into_iter().enumerate() {
            let center = Pos2::new(bx, by - 42.0 * i as f32);
            let br = Rect::from_center_size(center, Vec2::splat(38.0));
            let id = ui.make_persistent_id(("crox_map_zoom_btn", aid, selected_map, i));
            let response = ui.interact(br, id, Sense::click());
            let hovered = response.hovered();
            painter.circle_filled(center, 19.0, if hovered { Color32::from_rgb(238, 242, 248) } else { Color32::from_rgb(18, 23, 32) });
            painter.circle_stroke(center, 19.0, Stroke::new(1.0_f32, Color32::from_white_alpha(60)));
            painter.text(center, Align2::CENTER_CENTER, icon, fid(19.0, FONT_BOLD), if hovered { Color32::from_rgb(14, 18, 24) } else { Color32::from_rgb(235, 242, 250) });
            if hovered { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
            if response.clicked() {
                match act { 1 => { view_delta = 1.25; }, 2 => { view_delta = 0.8; }, _ => { acts.push(Act::Reset); } }
            }
        }
        // Escala / ayuda inferior izquierda.
        let hint = format!("Escala  ·  {}  ·  Rueda: zoom  ·  Arrastrar: mover  ·  {} %", maps[selected_map], (zoom * 100.0).round() as u32);
        painter.text(Pos2::new(rect.left() + 16.0, rect.bottom() - 18.0), Align2::LEFT_CENTER, hint, fid(10.0, FONT_SEMI), Color32::from_rgba_unmultiplied(224, 232, 244, 200));
        // Borde del lienzo.
        painter.rect_stroke(rect, 16.0, Stroke::new(1.0_f32, Color32::from_white_alpha(32)), egui::StrokeKind::Inside);
    } }; }

    if narrow {
        ui.allocate_ui_with_layout(Vec2::new(ctrl_w, map_h + 2.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(ctrl_w);
            ui.set_max_width(ctrl_w);
            controls_ui!()(app, ui);
        });
        ui.add_space(12.0);
        { map_ui!()(app, ui, avail_w.max(200.0), map_h); }
    } else {
        let map_w = (avail_w - ctrl_w - 16.0).max(260.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(ctrl_w, map_h + 2.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(ctrl_w);
                ui.set_max_width(ctrl_w);
                controls_ui!()(app, ui);
            });
            ui.add_space(16.0);
            { map_ui!()(app, ui, map_w, map_h); }
        });
    }

    // Aplicar estado de cámara y acciones recolectadas.
    app.map_search = search_buf;
    app.map_zoom = (zoom * view_delta).clamp(1.0, 4.5);
    if view_delta == 1.0 { app.map_pan = pan; }
    for act in acts {
        match act {
            Act::SetMap(i) => { app.map_selected_map = i; app.map_selected_poi = None; app.selected_pin_id = None; app.map_pan = Vec2::ZERO; }
            Act::ToggleMode(m) => { app.map_mode_filter = if app.map_mode_filter == m { 0 } else { m }; app.map_hide_all = false; }
            Act::ToggleHideAll => { app.map_hide_all = !app.map_hide_all; app.map_mode_filter = 0; }
            Act::ToggleCat(key) => {
                if app.map_hidden_cats.contains(&key) { app.map_hidden_cats.remove(&key); } else { app.map_hidden_cats.insert(key); }
            }
            Act::ToggleFound(id) => {
                if app.state.map_found.contains(&id) { app.state.map_found.retain(|x| x != &id); } else { app.state.map_found.push(id); }
                app.mark_dirty();
            }
            Act::SelectPoi(id) => { app.map_selected_poi = id; app.selected_pin_id = None; }
            Act::SelectPin(id) => { app.selected_pin_id = id.clone(); app.map_selected_poi = None; if let Some(pid) = id { let pin = app.state.map_pins.iter().find(|x| x.id == pid).cloned(); if let Some(pin) = pin { app.notify(format!("Pin guardado: {} ({:.0} %, {:.0} %)", pin.label, pin.x * 100.0, pin.y * 100.0), false); } } }
            Act::DeletePin(id) => { app.state.map_pins.retain(|x| x.id != id); app.selected_pin_id = None; app.mark_dirty(); }
            Act::Reset => { app.map_zoom = 1.0; app.map_pan = Vec2::ZERO; }
            Act::CenterSelected => {
                if let Some(sel) = &app.map_selected_poi {
                    if let Some(poi) = pois.iter().find(|po| &po.id == sel) {
                        let target = Vec2::new((0.5 - poi.x) * (if narrow { avail_w } else { avail_w - ctrl_w - 16.0 }) * app.map_zoom, (0.5 - poi.y) * map_h * app.map_zoom);
                        let len = target.length();
                        app.map_pan = if len > 1800.0 { target * (1800.0 / len) } else { target };
                        app.map_zoom = app.map_zoom.max(1.6);
                    }
                }
            }
        }
    }
}
