//! Crox Maps 1.6: catálogo de juegos con mapas + explorador cartográfico interactivo.
//! El arte de fondo es cartografía vectorial procedural original de Crox renderizada en tiempo real;
//! los POIs son datos de demostración deterministas por juego/mapa y los descubrimientos del
//! usuario se guardan en AppState::map_found. Los pines propios siguen en AppState::map_pins.
use crox_core::i18n::tr;
use crox_core::model::{Game, Language, MapPin};
use crox_core::theme::ThemePalette;
use egui::{Align, Align2, Color32, CornerRadius, CursorIcon, Layout, Mesh, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::{CroxApp, GameTab, Route};
use crate::ui::{badge, col, fid, truncated_galley, FONT_BOLD, FONT_SEMI};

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
    Category { key: "key", es: "Llave", en: "Key", base: 20, teleport: true, rgb: [242, 206, 98], group: 0 },
    Category { key: "treasure", es: "Tesoros", en: "Treasures", base: 58, teleport: false, rgb: [182, 222, 92], group: 0 },
    Category { key: "castellan", es: "Castellano", en: "Castellan", base: 6, teleport: false, rgb: [245, 152, 88], group: 0 },
    Category { key: "file", es: "Archivo", en: "Files", base: 27, teleport: false, rgb: [104, 198, 232], group: 0 },
    Category { key: "request", es: "Petición del Mercader", en: "Merchant Request", base: 8, teleport: false, rgb: [232, 134, 198], group: 0 },
    Category { key: "relic", es: "Reliquias", en: "Relics", base: 18, teleport: false, rgb: [178, 152, 244], group: 0 },
    Category { key: "challenge", es: "Desafíos", en: "Challenges", base: 12, teleport: false, rgb: [148, 218, 166], group: 0 },
    Category { key: "ammo", es: "Munición", en: "Ammo", base: 37, teleport: false, rgb: [96, 194, 226], group: 1 },
    Category { key: "loot", es: "Botín", en: "Loot", base: 179, teleport: false, rgb: [124, 180, 238], group: 1 },
    Category { key: "herb", es: "Hierbas", en: "Herbs", base: 25, teleport: false, rgb: [110, 212, 128], group: 1 },
    Category { key: "medicine", es: "Medicina", en: "Medicine", base: 4, teleport: false, rgb: [242, 118, 140], group: 1 },
    Category { key: "trader", es: "Tesoro del Mercader", en: "Merchant Treasure", base: 24, teleport: true, rgb: [246, 190, 108], group: 1 },
    Category { key: "material", es: "Materiales", en: "Materials", base: 20, teleport: false, rgb: [112, 206, 192], group: 1 },
];

#[derive(Clone, Copy)]
struct MapStyle {
    urban: bool,
    bg: [u8; 3],
    elev1: [u8; 3],
    elev2: [u8; 3],
    elev3: [u8; 3],
    contour: [u8; 3],
    water_deep: [u8; 3],
    water_mid: [u8; 3],
    shore: [u8; 3],
    road: [u8; 3],
    park: [u8; 3],
}

fn map_style(appid: u32) -> MapStyle {
    match appid {
        // Raccoon City (urban slate-cyan)
        3764200 => MapStyle {
            urban: true,
            bg: [13, 18, 22],
            elev1: [20, 27, 33],
            elev2: [26, 35, 42],
            elev3: [32, 43, 51],
            contour: [116, 138, 156],
            water_deep: [18, 34, 44],
            water_mid: [24, 45, 57],
            shore: [68, 98, 114],
            road: [112, 130, 146],
            park: [20, 31, 28],
        },
        // Spider-Man 2 (midnight indigo-slate)
        2651280 => MapStyle {
            urban: true,
            bg: [13, 15, 24],
            elev1: [20, 24, 37],
            elev2: [27, 32, 49],
            elev3: [34, 40, 60],
            contour: [122, 134, 168],
            water_deep: [17, 26, 44],
            water_mid: [23, 35, 58],
            shore: [68, 88, 128],
            road: [112, 124, 156],
            park: [18, 29, 32],
        },
        // Miles Morales (winter dusk slate-blue)
        1817190 => MapStyle {
            urban: true,
            bg: [14, 17, 25],
            elev1: [21, 26, 38],
            elev2: [28, 35, 50],
            elev3: [36, 44, 62],
            contour: [132, 146, 176],
            water_deep: [18, 29, 44],
            water_mid: [24, 38, 56],
            shore: [74, 96, 126],
            road: [120, 134, 162],
            park: [20, 30, 35],
        },
        // Mafia DE (noir charcoal-sepia)
        1030840 => MapStyle {
            urban: true,
            bg: [17, 17, 19],
            elev1: [25, 25, 28],
            elev2: [33, 32, 35],
            elev3: [41, 39, 42],
            contour: [142, 138, 132],
            water_deep: [20, 30, 36],
            water_mid: [27, 40, 48],
            shore: [78, 92, 98],
            road: [128, 124, 118],
            park: [24, 30, 26],
        },
        // Solo Leveling (arcane navy-slate)
        2373990 => MapStyle {
            urban: true,
            bg: [12, 16, 24],
            elev1: [18, 25, 38],
            elev2: [24, 34, 50],
            elev3: [31, 44, 62],
            contour: [108, 138, 174],
            water_deep: [16, 30, 48],
            water_mid: [22, 42, 66],
            shore: [68, 108, 148],
            road: [98, 128, 160],
            park: [17, 26, 40],
        },
        // Resident Evil 4 (dark olive-umber tactical)
        2050650 => MapStyle {
            urban: false,
            bg: [16, 20, 17],
            elev1: [23, 28, 22],
            elev2: [30, 35, 27],
            elev3: [39, 41, 32],
            contour: [142, 136, 114],
            water_deep: [20, 37, 48],
            water_mid: [28, 50, 63],
            shore: [74, 102, 114],
            road: [134, 122, 98],
            park: [22, 31, 22],
        },
        // Resident Evil Village (gothic slate-pine)
        1196590 => MapStyle {
            urban: false,
            bg: [14, 18, 22],
            elev1: [20, 26, 31],
            elev2: [27, 34, 41],
            elev3: [35, 43, 50],
            contour: [132, 146, 158],
            water_deep: [19, 33, 46],
            water_mid: [26, 45, 60],
            shore: [72, 98, 116],
            road: [118, 128, 138],
            park: [19, 28, 30],
        },
        // Final Fantasy VII Rebirth (coastal teal-highland)
        2909400 => MapStyle {
            urban: false,
            bg: [13, 20, 22],
            elev1: [20, 29, 30],
            elev2: [28, 38, 36],
            elev3: [37, 47, 42],
            contour: [128, 148, 138],
            water_deep: [18, 38, 52],
            water_mid: [25, 54, 70],
            shore: [78, 122, 132],
            road: [136, 132, 112],
            park: [20, 34, 30],
        },
        // Final Fantasy XVI (ash slate-umber)
        2515020 => MapStyle {
            urban: false,
            bg: [17, 17, 20],
            elev1: [24, 23, 26],
            elev2: [32, 29, 30],
            elev3: [41, 36, 35],
            contour: [142, 132, 122],
            water_deep: [20, 30, 40],
            water_mid: [27, 40, 52],
            shore: [76, 94, 108],
            road: [134, 122, 108],
            park: [24, 26, 26],
        },
        // The Last of Us Part II (PNW rain-slate)
        2531310 => MapStyle {
            urban: false,
            bg: [13, 19, 19],
            elev1: [19, 27, 25],
            elev2: [26, 35, 32],
            elev3: [33, 43, 38],
            contour: [118, 138, 130],
            water_deep: [18, 33, 40],
            water_mid: [25, 45, 54],
            shore: [70, 98, 106],
            road: [116, 124, 118],
            park: [18, 30, 26],
        },
        // Monster Hunter Wilds (dusk sandstone-slate)
        2246340 => MapStyle {
            urban: false,
            bg: [19, 18, 16],
            elev1: [27, 24, 21],
            elev2: [36, 31, 26],
            elev3: [45, 39, 32],
            contour: [152, 136, 112],
            water_deep: [22, 36, 42],
            water_mid: [30, 48, 56],
            shore: [82, 104, 110],
            road: [148, 128, 102],
            park: [26, 30, 23],
        },
        // Lost Soul Aside (twilight slate-bronze)
        3378960 => MapStyle {
            urban: false,
            bg: [16, 17, 23],
            elev1: [23, 24, 32],
            elev2: [31, 31, 40],
            elev3: [40, 39, 49],
            contour: [134, 134, 154],
            water_deep: [20, 32, 48],
            water_mid: [28, 43, 62],
            shore: [78, 98, 126],
            road: [128, 122, 132],
            park: [22, 26, 34],
        },
        // Resident Evil Revelations 2 (bleak island slate-umber)
        287290 => MapStyle {
            urban: false,
            bg: [15, 17, 18],
            elev1: [22, 24, 24],
            elev2: [29, 31, 30],
            elev3: [37, 38, 36],
            contour: [132, 130, 120],
            water_deep: [19, 33, 41],
            water_mid: [26, 44, 54],
            shore: [72, 94, 104],
            road: [122, 116, 106],
            park: [21, 27, 24],
        },
        _ => MapStyle {
            urban: false,
            bg: [14, 18, 22],
            elev1: [21, 27, 32],
            elev2: [28, 35, 41],
            elev3: [36, 44, 50],
            contour: [124, 138, 152],
            water_deep: [19, 34, 46],
            water_mid: [26, 46, 61],
            shore: [72, 98, 114],
            road: [118, 128, 138],
            park: [19, 28, 29],
        },
    }
}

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

fn is_diamond_cat(key: &str, teleport: bool) -> bool {
    teleport || matches!(key, "key" | "treasure" | "request" | "relic" | "trader")
}

fn rgba(rgb: [u8; 3], a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], a)
}

fn organic_poly(center: Pos2, rx: f32, ry: f32, phase: f32, wob: f32, steps: usize) -> Vec<Pos2> {
    let mut pts = Vec::with_capacity(steps);
    for i in 0..steps {
        let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
        let r = 1.0
            + wob * (a * 2.0 + phase).cos()
            + wob * 0.58 * (a * 3.0 - phase * 1.37).sin()
            + wob * 0.28 * (a * 5.0 + phase * 0.71).cos();
        pts.push(Pos2::new(center.x + a.cos() * rx * r, center.y + a.sin() * ry * r));
    }
    pts
}

fn fill_star_poly(painter: &egui::Painter, center: Pos2, pts: &[Pos2], color: Color32) {
    if pts.len() < 3 { return; }
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);
    for pt in pts {
        mesh.colored_vertex(*pt, color);
    }
    let n = pts.len() as u32;
    for i in 0..n {
        let next = (i + 1) % n;
        mesh.add_triangle(0, 1 + i, 1 + next);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn star_points(center: Pos2, r_out: f32, r_in: f32) -> Vec<Pos2> {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { r_out } else { r_in };
        pts.push(center + Vec2::new(a.cos() * r, a.sin() * r));
    }
    pts
}

/// Iconos vectoriales para los segmentos de filtros/orden del catálogo de mapas.
fn draw_inline_icon(painter: &egui::Painter, center: Pos2, kind: u8, color: Color32, size: f32) {
    let s = size;
    let st = Stroke::new(1.25_f32, color);
    match kind {
        0 => {
            // Todos: rejilla 2x2
            for dx in [-0.5_f32, 0.5] {
                for dy in [-0.5_f32, 0.5] {
                    let r = Rect::from_center_size(center + Vec2::new(dx * s * 0.92, dy * s * 0.92), Vec2::splat(s * 0.40));
                    painter.rect_filled(r, 1.2, color);
                }
            }
        }
        1 => {
            // Favoritos: estrella limpia
            painter.add(egui::Shape::closed_line(star_points(center + Vec2::new(0.0, 0.3), s * 0.72, s * 0.32), st));
        }
        2 => {
            // Teletransportación: rayo
            let upper = vec![
                center + Vec2::new(0.20 * s, -0.62 * s),
                center + Vec2::new(-0.44 * s, 0.08 * s),
                center + Vec2::new(0.06 * s, 0.08 * s),
            ];
            let lower = vec![
                center + Vec2::new(-0.06 * s, -0.08 * s),
                center + Vec2::new(0.44 * s, -0.08 * s),
                center + Vec2::new(-0.18 * s, 0.62 * s),
            ];
            painter.add(egui::Shape::convex_polygon(upper, color, Stroke::NONE));
            painter.add(egui::Shape::convex_polygon(lower, color, Stroke::NONE));
        }
        _ => {
            // Posición en vivo: señal
            painter.circle_stroke(center, s * 0.56, st);
            painter.circle_filled(center, s * 0.20, color);
        }
    }
}

/// Track segmentado en cápsula (filtros y orden). kind == 255 => sin icono.
fn seg_track(ui: &mut Ui, p: &ThemePalette, id_salt: &str, items: &[(u8, &str)], active: usize) -> Option<usize> {
    let font = fid(12.0, FONT_BOLD);
    let mut widths: Vec<f32> = Vec::new();
    let mut total = 0.0_f32;
    for (icon, label) in items {
        let tw = ui.painter().layout_no_wrap((*label).to_string(), font.clone(), Color32::WHITE).size().x;
        let w = if *icon == 255 { tw + 30.0 } else { tw + 30.0 + 18.0 };
        widths.push(w);
        total += w;
    }
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total.max(40.0), 36.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 18.0, col(p.surface_alt));
    let mut x = rect.left();
    let mut clicked = None;
    for (i, (icon, label)) in items.iter().enumerate() {
        let sr = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(widths[i], rect.height()));
        let resp = ui.interact(sr, ui.id().with((id_salt, i)), Sense::click());
        if i == active {
            painter.rect_filled(sr.shrink2(Vec2::new(2.0, 3.0)), 15.0, col(p.surface_hover));
        }
        let fg = if i == active { Color32::from_rgb(246, 248, 252) } else { Color32::from_rgba_unmultiplied(226, 232, 242, 200) };
        let g = painter.layout_no_wrap((*label).to_string(), font.clone(), fg);
        let tw = g.size().x;
        let extra = if *icon == 255 { 0.0 } else { 17.0 };
        let mut tx = sr.center().x - (tw + extra) * 0.5;
        if *icon != 255 {
            draw_inline_icon(&painter, Pos2::new(tx + 5.5, sr.center().y), *icon, fg, 11.5);
            tx += extra;
        }
        painter.galley(Pos2::new(tx, sr.center().y - g.size().y * 0.5), g, fg);
        if resp.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
        if resp.clicked() { clicked = Some(i); }
        x += widths[i];
    }
    clicked
}

/// Masks the four square corners outside a rounded rectangle so vector map layers
/// never poke past rounded card/canvas borders.
fn paint_rounded_mask(painter: &egui::Painter, rect: Rect, radius: f32, bg: Color32) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    if r <= 0.5 { return; }
    let segs = 8usize;
    let corners = [
        (rect.left_top(), Pos2::new(rect.left() + r, rect.top() + r), std::f32::consts::PI, std::f32::consts::FRAC_PI_2 * 3.0),
        (rect.right_top(), Pos2::new(rect.right() - r, rect.top() + r), std::f32::consts::FRAC_PI_2 * 3.0, std::f32::consts::TAU),
        (rect.right_bottom(), Pos2::new(rect.right() - r, rect.bottom() - r), 0.0, std::f32::consts::FRAC_PI_2),
        (rect.left_bottom(), Pos2::new(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
    ];
    for (outer, center, a0, a1) in corners {
        let mut mesh = Mesh::default();
        mesh.colored_vertex(outer, bg);
        for i in 0..=segs {
            let a = a0 + (a1 - a0) * (i as f32 / segs as f32);
            mesh.colored_vertex(Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r), bg);
        }
        for i in 0..segs as u32 {
            mesh.add_triangle(0, 1 + i, 2 + i);
        }
        painter.add(egui::Shape::mesh(mesh));
    }
}

fn paint_tactical_grid(painter: &egui::Painter, clip: Rect, img_rect: Rect, style: &MapStyle, show_labels: bool) {
    let cols = 10usize;
    let rows = 6usize;
    let line_stroke = Stroke::new(1.0_f32, rgba(style.contour, if show_labels { 16 } else { 10 }));
    for i in 1..cols {
        let x = img_rect.left() + img_rect.width() * (i as f32 / cols as f32);
        if x >= clip.left() && x <= clip.right() {
            painter.line_segment([Pos2::new(x, clip.top()), Pos2::new(x, clip.bottom())], line_stroke);
        }
    }
    for j in 1..rows {
        let y = img_rect.top() + img_rect.height() * (j as f32 / rows as f32);
        if y >= clip.top() && y <= clip.bottom() {
            painter.line_segment([Pos2::new(clip.left(), y), Pos2::new(clip.right(), y)], line_stroke);
        }
    }
    if show_labels {
        let tick = Stroke::new(1.0_f32, rgba(style.contour, 34));
        for i in 1..cols {
            let x = img_rect.left() + img_rect.width() * (i as f32 / cols as f32);
            for j in 1..rows {
                let y = img_rect.top() + img_rect.height() * (j as f32 / rows as f32);
                if clip.contains(Pos2::new(x, y)) {
                    painter.line_segment([Pos2::new(x - 3.5, y), Pos2::new(x + 3.5, y)], tick);
                    painter.line_segment([Pos2::new(x, y - 3.5), Pos2::new(x, y + 3.5)], tick);
                }
            }
        }
        // Sector markers at very low alpha.
        let lc = rgba(style.contour, 46);
        let labels = ["A", "B", "C", "D", "E", "F"];
        for (j, ch) in labels.iter().enumerate() {
            for i in [0usize, 3, 6, 9] {
                let x = img_rect.left() + img_rect.width() * ((i as f32 + 0.14) / cols as f32);
                let y = img_rect.top() + img_rect.height() * ((j as f32 + 0.18) / rows as f32);
                let p = Pos2::new(x, y);
                if clip.shrink(28.0).contains(p) {
                    painter.text(p, Align2::LEFT_TOP, format!("{}{}", ch, i + 1), fid(8.6, FONT_SEMI), lc);
                }
            }
        }
    }
}

fn paint_tactical_map(painter: &egui::Painter, clip: Rect, img_rect: Rect, appid: u32, map_idx: usize, compact: bool, radius: f32) {
    let style = map_style(appid);
    let w = img_rect.width();
    let h = img_rect.height();
    let mut rng = (appid as u64).wrapping_mul(0x517CC1B727220A95).wrapping_add((map_idx as u64 + 1) * 0x9E3779B97F4A7C15);

    // Calm base fill.
    painter.rect_filled(clip, radius, col(style.bg));

    let to_screen = |nx: f32, ny: f32| -> Pos2 {
        Pos2::new(img_rect.left() + nx * w, img_rect.top() + ny * h)
    };

    if style.urban {
        // Soft district park/plaza patches.
        let park_steps = if compact { 20 } else { 32 };
        for _ in 0..3 {
            let cx = 0.14 + next01(&mut rng) * 0.72;
            let cy = 0.18 + next01(&mut rng) * 0.64;
            let rx = (0.07 + next01(&mut rng) * 0.06) * w;
            let ry = (0.08 + next01(&mut rng) * 0.07) * h;
            let ph = next01(&mut rng) * std::f32::consts::TAU;
            let center = to_screen(cx, cy);
            let pts = organic_poly(center, rx, ry, ph, 0.18, park_steps);
            fill_star_poly(painter, center, &pts, col(style.park));
            painter.add(egui::Shape::closed_line(pts, Stroke::new(1.0_f32, rgba(style.contour, 18))));
        }

        // Smooth winding river along upper region (no harsh slashes).
        let river_y0 = 0.16 + (map_idx as f32 * 0.07) % 0.16;
        let river_amp = 0.045 + next01(&mut rng) * 0.025;
        let river_ph = next01(&mut rng) * std::f32::consts::TAU;
        let segs = if compact { 24 } else { 48 };
        let river_pts: Vec<Pos2> = (0..=segs).map(|i| {
            let t = i as f32 / segs as f32;
            let y = river_y0 + (t * std::f32::consts::TAU * 1.15 + river_ph).sin() * river_amp
                + (t * std::f32::consts::TAU * 2.4 - river_ph * 0.5).cos() * (river_amp * 0.25);
            to_screen(t, y)
        }).collect();
        let rw = (h * 0.085).clamp(10.0, 56.0);
        painter.add(egui::Shape::line(river_pts.clone(), Stroke::new(rw + 6.0, rgba(style.shore, 36))));
        painter.add(egui::Shape::line(river_pts.clone(), Stroke::new(rw, col(style.water_mid))));
        painter.add(egui::Shape::line(river_pts, Stroke::new(rw * 0.45, col(style.water_deep))));

        // Clean orthogonal city block grid & architectural footprints.
        let cols = if compact { 8 } else { 14 };
        let rows = if compact { 5 } else { 9 };
        let cell_w = w / cols as f32;
        let cell_h = h / rows as f32;
        let mut v_roads = vec![0.0_f32];
        let mut h_roads = vec![0.0_f32];
        for i in 1..cols { v_roads.push(i as f32 / cols as f32); }
        for j in 1..rows { h_roads.push(j as f32 / rows as f32); }

        for j in 0..rows {
            for i in 0..cols {
                let nx = (i as f32 + 0.5) / cols as f32;
                let ny = (j as f32 + 0.5) / rows as f32;
                let ry_at = river_y0 + (nx * std::f32::consts::TAU * 1.15 + river_ph).sin() * river_amp
                    + (nx * std::f32::consts::TAU * 2.4 - river_ph * 0.5).cos() * (river_amp * 0.25);
                if (ny - ry_at).abs() < 0.075 { continue; }

                let pad = if compact { 3.5 } else { 6.0 };
                let bx = img_rect.left() + i as f32 * cell_w + pad;
                let by = img_rect.top() + j as f32 * cell_h + pad;
                let bw = (cell_w - pad * 2.0).max(4.0);
                let bh = (cell_h - pad * 2.0).max(4.0);
                let block = Rect::from_min_size(Pos2::new(bx, by), Vec2::new(bw, bh));
                if !block.intersects(clip) { continue; }

                let split = next01(&mut rng);
                let shade = match (next01(&mut rng) * 3.0) as u8 { 0 => style.elev1, 1 => style.elev2, _ => style.elev3 };
                let stroke = Stroke::new(1.0_f32, rgba(style.contour, if compact { 12 } else { 20 }));
                if split < 0.16 {
                    // Small green courtyard / plaza block.
                    painter.rect_filled(block, 3.0, col(style.park));
                    painter.rect_stroke(block, 3.0, Stroke::new(1.0_f32, rgba(style.contour, 14)), egui::StrokeKind::Inside);
                } else if split < 0.56 && bw > 22.0 {
                    let frac = 0.40 + next01(&mut rng) * 0.22;
                    let gap = if compact { 2.5 } else { 4.0 };
                    let left_b = Rect::from_min_size(block.min, Vec2::new((bw * frac - gap * 0.5).max(3.0), bh));
                    let right_b = Rect::from_min_size(Pos2::new(left_b.right() + gap, block.top()), Vec2::new((block.right() - left_b.right() - gap).max(3.0), bh));
                    painter.rect_filled(left_b, 2.5, col(shade));
                    painter.rect_filled(right_b, 2.5, col(style.elev1));
                    if !compact {
                        painter.rect_stroke(left_b, 2.5, stroke, egui::StrokeKind::Inside);
                        painter.rect_stroke(right_b, 2.5, stroke, egui::StrokeKind::Inside);
                    }
                } else if split < 0.80 && bh > 18.0 {
                    let frac = 0.42 + next01(&mut rng) * 0.20;
                    let gap = if compact { 2.5 } else { 4.0 };
                    let top_b = Rect::from_min_size(block.min, Vec2::new(bw, (bh * frac - gap * 0.5).max(3.0)));
                    let bot_b = Rect::from_min_size(Pos2::new(block.left(), top_b.bottom() + gap), Vec2::new(bw, (block.bottom() - top_b.bottom() - gap).max(3.0)));
                    painter.rect_filled(top_b, 2.5, col(style.elev2));
                    painter.rect_filled(bot_b, 2.5, col(shade));
                    if !compact {
                        painter.rect_stroke(top_b, 2.5, stroke, egui::StrokeKind::Inside);
                        painter.rect_stroke(bot_b, 2.5, stroke, egui::StrokeKind::Inside);
                    }
                } else {
                    painter.rect_filled(block, 2.5, col(shade));
                    if !compact { painter.rect_stroke(block, 2.5, stroke, egui::StrokeKind::Inside); }
                }
            }
        }

        // Subtle muted arterial avenues (strictly orthogonal, never diagonal slashes).
        let minor_st = Stroke::new(1.0_f32, rgba(style.road, if compact { 18 } else { 26 }));
        let major_st = Stroke::new(if compact { 1.6_f32 } else { 2.4_f32 }, rgba(style.road, if compact { 32 } else { 46 }));
        let maj_v = [cols / 3, (cols * 2) / 3];
        let maj_h = [rows / 2, (rows * 3) / 4];
        for (idx, nx) in v_roads.iter().enumerate() {
            if idx == 0 { continue; }
            let x = img_rect.left() + nx * w;
            if x >= clip.left() && x <= clip.right() {
                let st = if maj_v.contains(&idx) { major_st } else { minor_st };
                painter.line_segment([Pos2::new(x, clip.top()), Pos2::new(x, clip.bottom())], st);
            }
        }
        for (idx, ny) in h_roads.iter().enumerate() {
            if idx == 0 { continue; }
            let y = img_rect.top() + ny * h;
            if y >= clip.top() && y <= clip.bottom() {
                let st = if maj_h.contains(&idx) { major_st } else { minor_st };
                painter.line_segment([Pos2::new(clip.left(), y), Pos2::new(clip.right(), y)], st);
            }
        }
    } else {
        // Organic topographic contour bands (smooth multi-harmonic rings, zero raw ovals).
        let steps = if compact { 26 } else { 46 };
        let massif_count = if compact { 4 } else { 6 };
        let mut centers: Vec<(f32, f32)> = Vec::with_capacity(massif_count);
        for k in 0..massif_count {
            let mut cx = 0.12 + next01(&mut rng) * 0.76;
            let mut cy = 0.14 + next01(&mut rng) * 0.72;
            // Push major ridges away from the central-east lake basin.
            if cx > 0.56 && cx < 0.84 && cy > 0.28 && cy < 0.72 {
                if k % 2 == 0 { cx = 0.26 + next01(&mut rng) * 0.24; } else { cy = 0.16 + next01(&mut rng) * 0.12; }
            }
            centers.push((cx, cy));
            let base_rx = (0.15 + next01(&mut rng) * 0.12) * w;
            let base_ry = (0.17 + next01(&mut rng) * 0.13) * h;
            let ph = next01(&mut rng) * std::f32::consts::TAU;
            let center = to_screen(cx, cy);

            let layers = [
                (1.18_f32, style.elev1, 18u8),
                (0.84_f32, style.elev2, 24u8),
                (0.54_f32, style.elev3, 30u8),
            ];
            for (sc, rgb, alpha) in layers {
                let pts = organic_poly(center, base_rx * sc, base_ry * sc, ph + sc * 0.4, 0.16, steps);
                fill_star_poly(painter, center, &pts, col(rgb));
                painter.add(egui::Shape::closed_line(pts, Stroke::new(1.0_f32, rgba(style.contour, if compact { alpha / 2 } else { alpha }))));
            }
            if !compact {
                // Extra fine crest contour line.
                let pts = organic_poly(center, base_rx * 0.30, base_ry * 0.30, ph + 0.9, 0.14, steps);
                painter.add(egui::Shape::closed_line(pts, Stroke::new(1.0_f32, rgba(style.contour, 34))));
            }
        }

        // Subtle forest/moss patches.
        for _ in 0..3 {
            let cx = 0.08 + next01(&mut rng) * 0.46;
            let cy = 0.14 + next01(&mut rng) * 0.72;
            let rx = (0.09 + next01(&mut rng) * 0.07) * w;
            let ry = (0.08 + next01(&mut rng) * 0.06) * h;
            let ph = next01(&mut rng) * std::f32::consts::TAU;
            let center = to_screen(cx, cy);
            let pts = organic_poly(center, rx, ry, ph, 0.20, steps / 2 + 8);
            fill_star_poly(painter, center, &pts, rgba(style.park, 150));
        }

        // Subtle curving trails connecting terrain regions (muted stone, never neon lime).
        let road_stroke = Stroke::new(if compact { 1.1_f32 } else { 1.5_f32 }, rgba(style.road, if compact { 30 } else { 44 }));
        let trail_pts = |a: (f32, f32), b: (f32, f32), bend: f32| -> Vec<Pos2> {
            let segs = if compact { 14 } else { 24 };
            let dx = b.0 - a.0;
            let dy = b.1 - a.1;
            let len = (dx * dx + dy * dy).sqrt().max(0.001);
            let nx = -dy / len;
            let ny = dx / len;
            (0..=segs).map(|i| {
                let t = i as f32 / segs as f32;
                let arc = (t * std::f32::consts::PI).sin() * bend;
                to_screen(a.0 + dx * t + nx * arc, a.1 + dy * t + ny * arc)
            }).collect()
        };
        if centers.len() >= 3 {
            painter.add(egui::Shape::line(trail_pts((0.04, 0.56), centers[0], 0.04), road_stroke));
            painter.add(egui::Shape::line(trail_pts(centers[0], centers[1], -0.05), road_stroke));
            painter.add(egui::Shape::line(trail_pts(centers[1], centers[2], 0.04), road_stroke));
            painter.add(egui::Shape::line(trail_pts(centers[2], (0.96, 0.72), -0.04), road_stroke));
        }

        // Gentle winding river tributary into the lake.
        let trib_pts: Vec<Pos2> = (0..=28).map(|i| {
            let t = i as f32 / 28.0;
            let x = 0.70 + (t - 0.5) * 0.07 + (t * std::f32::consts::TAU * 1.1).sin() * 0.035;
            let y = t * 0.44;
            to_screen(x, y)
        }).collect();
        painter.add(egui::Shape::line(trib_pts.clone(), Stroke::new(if compact { 5.0_f32 } else { 11.0_f32 }, rgba(style.shore, 28))));
        painter.add(egui::Shape::line(trib_pts, Stroke::new(if compact { 3.2_f32 } else { 7.0_f32 }, col(style.water_mid))));

        // Smooth organic lake basin matching build_pois water avoidance (0.57..0.83 x 0.30..0.70).
        let lake_c = to_screen(0.70, 0.50);
        let lake_rx = 0.115 * w;
        let lake_ry = 0.165 * h;
        let lake_ph = (map_idx as f32) * 0.85 + 0.4;
        let shore_pts = organic_poly(lake_c, lake_rx * 1.07, lake_ry * 1.07, lake_ph, 0.12, steps);
        let water_pts = organic_poly(lake_c, lake_rx, lake_ry, lake_ph, 0.12, steps);
        let deep_pts = organic_poly(lake_c, lake_rx * 0.66, lake_ry * 0.64, lake_ph + 0.2, 0.10, steps);
        fill_star_poly(painter, lake_c, &shore_pts, rgba(style.shore, 46));
        fill_star_poly(painter, lake_c, &water_pts, col(style.water_mid));
        fill_star_poly(painter, lake_c, &deep_pts, col(style.water_deep));
        painter.add(egui::Shape::closed_line(water_pts, Stroke::new(1.0_f32, rgba(style.shore, if compact { 44 } else { 72 }))));
        if !compact {
            painter.add(egui::Shape::closed_line(deep_pts, Stroke::new(1.0_f32, rgba(style.shore, 36))));
        }
    }

    // Subtle tactical grid overlay.
    paint_tactical_grid(painter, clip, img_rect, &style, !compact);
}

fn build_pois(appid: u32, map_idx: usize, lang: Language) -> Vec<Poi> {
    let mut out = Vec::new();
    let mut rng = (appid as u64).wrapping_mul(0x9E3779B1).wrapping_add((map_idx as u64 + 1) * 0x85EBCA6B);
    for (ci, c) in CATEGORIES.iter().enumerate() {
        let n = cat_count(appid, c.base);
        // Distribución en cúmulos: varios centros por categoría para que el mapa parezca orgánico.
        let clusters: Vec<(f32, f32)> = (0..5).map(|_| (0.10 + next01(&mut rng) * 0.80, 0.10 + next01(&mut rng) * 0.78)).collect();
        let terrain = !map_style(appid).urban;
        for i in 0..n {
            let (mut x, mut y) = if i % 3 == 0 {
                (0.06 + next01(&mut rng) * 0.88, 0.06 + next01(&mut rng) * 0.86)
            } else {
                let (cx, cy) = clusters[i % clusters.len()];
                let ang = next01(&mut rng) * std::f32::consts::TAU;
                let rad = next01(&mut rng).powf(0.7) * 0.15;
                (cx + ang.cos() * rad, cy + ang.sin() * rad * 0.72)
            };
            // En mapas de terreno, desplaza pins fuera del lago central (aprox. 0.57..0.83 x 0.30..0.70).
            if terrain && x > 0.57 && x < 0.83 && y > 0.30 && y < 0.70 {
                if x < 0.70 { x = 0.54 - (x - 0.57) * 1.6; } else { x = 0.85 + (x - 0.80) * 1.1; }
            }
            x = x.clamp(0.03, 0.97); y = y.clamp(0.04, 0.96);
            let teleport = c.teleport && (i % 2 == 0 || c.key == "key");
            out.push(Poi {
                id: format!("m-{appid}-{map_idx}-{}-{i}", c.key),
                label: format!("{} #{}", tr(lang, c.es, c.en), i + 1),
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
    let color = if favorite { accent } else if resp.hovered() { Color32::WHITE } else { Color32::from_rgb(236, 240, 246) };
    let sc = center + Vec2::new(0.0, 0.6);
    let pts = star_points(sc, 10.4, 4.6);
    let painter = ui.painter();
    if favorite {
        fill_star_poly(painter, sc, &pts, color);
    } else {
        painter.add(egui::Shape::closed_line(pts, Stroke::new(1.5_f32, color)));
    }
    if resp.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    resp.clicked()
}

fn mode_button(ui: &mut Ui, p: &ThemePalette, w: f32, h: f32, kind: u8, label: &str, active: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hovered = resp.hovered();
    let fill = if active {
        col(p.accent_soft)
    } else if hovered {
        col(p.surface_hover)
    } else {
        col(p.surface_alt)
    };
    let fg = if active { col(p.accent) } else { col(p.text_primary) };
    let ic = if active { col(p.accent) } else { col(p.text_muted) };
    let border = if active { col(p.accent) } else { col(p.border) };
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 10.0, fill);
    painter.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);

    let icon_c = Pos2::new(rect.center().x, rect.top() + 17.5);
    let st = Stroke::new(1.4_f32, ic);
    match kind {
        0 => {
            // Hide / crossed circle
            painter.circle_stroke(icon_c, 5.5, st);
            painter.line_segment([icon_c + Vec2::new(-3.8, 3.8), icon_c + Vec2::new(3.8, -3.8)], st);
        }
        1 => {
            // Teleport / crisp two-triangle lightning bolt (avoids concave polygon fill artifacts).
            let upper = vec![
                icon_c + Vec2::new(1.6, -6.5),
                icon_c + Vec2::new(-3.8, 0.8),
                icon_c + Vec2::new(0.6, 0.8),
            ];
            let lower = vec![
                icon_c + Vec2::new(-0.6, -0.8),
                icon_c + Vec2::new(3.8, -0.8),
                icon_c + Vec2::new(-1.6, 6.5),
            ];
            painter.add(egui::Shape::convex_polygon(upper, ic, Stroke::NONE));
            painter.add(egui::Shape::convex_polygon(lower, ic, Stroke::NONE));
        }
        _ => {
            // Unfound / target bullseye
            painter.circle_stroke(icon_c, 5.5, st);
            painter.circle_filled(icon_c, 2.2, ic);
        }
    }

    let fs = if label.chars().count() > 11 { 8.0 } else { 8.8 };
    let g = truncated_galley(&painter, label, fid(fs, FONT_BOLD), fg, (w - 2.0).max(20.0));
    painter.galley(Pos2::new(rect.center().x - g.size().x * 0.5, rect.bottom() - 12.0 - g.size().y * 0.5), g, fg);
    if hovered { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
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

/// Explorador de mapas embebido en la pestaña «Mapa» de la ficha de juego.
pub fn render_game_map(app: &mut CroxApp, ui: &mut Ui) {
    if app.selected_map_game.cfg_is_usable(app) {
        render_explorer(app, ui);
    } else {
        ui.label(RichText::new(tr(app.lang(), "Este juego no tiene mapas disponibles.", "This game has no maps available.")).font(fid(13.0, FONT_BOLD)).color(col(app.palette().text_primary)));
    }
}

/// Nombre corto del mapa principal para la miniatura del rail derecho.
pub fn map_display_name(game: &Game) -> String {
    map_names(game).first().copied().unwrap_or("Mapa principal").to_string()
}

/// Miniatura 400×140 del mapa para el rail derecho de la ficha de juego.
pub fn render_thumb(app: &CroxApp, ui: &mut Ui, game: &Game, rect: Rect) {
    let aid = appid(game);
    if let Some(tid) = app.art.map_bg(aid) {
        egui::Image::new(egui::load::SizedTexture::new(tid, rect.size()))
            .fit_to_exact_size(rect.size())
            .corner_radius(CornerRadius::same(10))
            .paint_at(ui, rect);
        return;
    }
    let painter = ui.painter_at(rect);
    paint_tactical_map(&painter, rect, rect, aid, 0, true, 10.0);
    paint_rounded_mask(&painter, rect, 10.0, col(app.palette().canvas));
}

trait CfgGame {
    fn cfg_is_usable(&self, app: &CroxApp) -> bool;
}
impl CfgGame for String {
    fn cfg_is_usable(&self, app: &CroxApp) -> bool {
        !self.is_empty() && app.state.find_game(self).is_some()
    }
}

/// Switch de vista en cápsula (rejilla / lista). Devuelve Some(true) para lista.
fn view_capsule(ui: &mut Ui, p: &ThemePalette, list: bool) -> Option<bool> {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(78.0, 36.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 18.0, col(p.surface_alt));
    let grid_r = Rect::from_center_size(Pos2::new(rect.left() + 20.0, rect.center().y), Vec2::new(34.0, 30.0));
    let list_r = Rect::from_center_size(Pos2::new(rect.right() - 20.0, rect.center().y), Vec2::new(34.0, 30.0));
    let r_grid = ui.interact(grid_r, ui.id().with("crox_map_view_grid"), Sense::click());
    let r_list = ui.interact(list_r, ui.id().with("crox_map_view_list"), Sense::click());
    let active_r = if list { list_r } else { grid_r };
    painter.rect_filled(active_r.shrink2(Vec2::new(1.0, 3.0)), 13.0, col(p.surface_hover));
    let grid_c = if !list { Color32::from_rgb(246, 248, 252) } else { col(p.text_muted) };
    let list_c = if list { Color32::from_rgb(246, 248, 252) } else { col(p.text_muted) };
    let gc = grid_r.center();
    for dx in [-7.0_f32, 1.0] {
        for dy in [-7.0_f32, 1.0] {
            painter.rect_filled(Rect::from_min_size(gc + Vec2::new(dx, dy), Vec2::new(6.0, 6.0)), 1.5, grid_c);
        }
    }
    let lc = list_r.center();
    for k in -1..=1 {
        let y = lc.y + k as f32 * 6.0;
        painter.rect_filled(Rect::from_min_size(Pos2::new(lc.x - 8.0, y - 1.3), Vec2::new(16.0, 2.6)), 1.0, list_c);
    }
    let mut out = None;
    if r_grid.hovered() || r_list.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    if r_grid.clicked() { out = Some(false); }
    if r_list.clicked() { out = Some(true); }
    out
}

/// Botón flotante «↓ Todos» que restablece filtros y búsqueda del catálogo.
fn gallery_reset_float(app: &mut CroxApp, ui: &mut Ui) {
    let clip = ui.clip_rect();
    let pos = Pos2::new(clip.left() + 26.0, clip.bottom() - 58.0);
    let ctx = ui.ctx().clone();
    egui::Area::new(egui::Id::new("crox_maps_reset_float"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(&ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(106.0, 38.0), Sense::click());
            let hovered = resp.hovered();
            let painter = ui.painter();
            painter.rect_filled(rect, 12.0, if hovered { Color32::from_rgb(48, 52, 60) } else { Color32::from_rgb(31, 34, 40) });
            painter.rect_stroke(rect, 12.0, Stroke::new(1.0_f32, Color32::from_white_alpha(34)), egui::StrokeKind::Inside);
            let g = truncated_galley(painter, "↓  Todos", fid(12.5, FONT_BOLD), Color32::WHITE, rect.width() - 20.0);
            painter.galley(Pos2::new(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5), g, Color32::WHITE);
            if hovered { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
            if resp.clicked() {
                app.map_gallery_filter = 0;
                app.map_gallery_sort = 0;
                app.map_gallery_search.clear();
            }
        });
}

fn render_gallery_card(
    ui: &mut Ui,
    app: &CroxApp,
    p: &ThemePalette,
    lang: Language,
    g: &Game,
    card_w: f32,
    highlight_hover: bool,
) -> (bool, bool) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(card_w, 216.0), Sense::click());
    let painter = ui.painter_at(rect);
    let hovered = resp.hovered();
    let aid = appid(g);
    // Crisp vector tactical map preview matching the explorer.
    paint_tactical_map(&painter, rect, rect, aid, 0, true, 14.0);
    // Smooth bottom gradient scrim for legible title.
    for k in 0..18 {
        let t = k as f32 / 17.0;
        let y0 = rect.bottom() - 122.0 + 122.0 * t;
        painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), y0), Pos2::new(rect.right(), rect.bottom())), 0.0, Color32::from_rgba_unmultiplied(6, 9, 14, (t * 208.0) as u8));
    }
    paint_rounded_mask(&painter, rect, 14.0, col(p.canvas));
    let stroke_w = if highlight_hover && hovered { 1.8_f32 } else { 1.0_f32 };
    let stroke_c = if highlight_hover && hovered { col(p.accent) } else { Color32::from_white_alpha(36) };
    painter.rect_stroke(rect, 14.0, Stroke::new(stroke_w, stroke_c), egui::StrokeKind::Inside);
    // Badge "N MAPAS" solo si el juego tiene más de un mapa real (multicapa).
    let n_maps = map_names(g).len();
    if n_maps > 1 {
        let badge_text = format!("{} {}", n_maps, tr(lang, "MAPAS", "MAPS"));
        let bg = painter.layout_no_wrap(badge_text, fid(10.0, FONT_BOLD), Color32::from_rgb(16, 20, 26));
        let brect = Rect::from_min_size(rect.min + Vec2::new(14.0, 14.0), Vec2::new(bg.size().x + 16.0, 22.0));
        painter.rect_filled(brect, 6.0, Color32::from_rgb(232, 238, 246));
        painter.galley(Pos2::new(brect.center().x - bg.size().x * 0.5, brect.center().y - bg.size().y * 0.5), bg, Color32::from_rgb(16, 20, 26));
    }
    // Cover + truncated title (never overlaps star button).
    let cover = g.steam_app_id.and_then(|a| app.art.cover(a)).or_else(|| g.steam_app_id.and_then(|a| app.art.icon(a)));
    paint_cover(ui, cover, Rect::from_min_size(Pos2::new(rect.left() + 14.0, rect.bottom() - 64.0), Vec2::new(34.0, 48.0)), 5.0);
    let title_max_w = (rect.width() - 58.0 - 52.0).max(60.0);
    let tg = truncated_galley(&painter, &g.title, fid(16.5, FONT_BOLD), Color32::WHITE, title_max_w);
    painter.galley(Pos2::new(rect.left() + 58.0, rect.bottom() - 40.0 - tg.size().y * 0.5), tg, Color32::WHITE);
    let star_c = Pos2::new(rect.right() - 28.0, rect.bottom() - 28.0);
    let fav_clicked = star_button(ui, star_c, g.favorite, col(p.accent));
    let card_clicked = !fav_clicked && resp.clicked();
    if hovered && !fav_clicked { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    (card_clicked, fav_clicked)
}

fn render_gallery(app: &mut CroxApp, ui: &mut Ui) {
    let p = app.palette();
    let lang = app.lang();
    let acts: Vec<Act> = Vec::new();
    let avail = ui.available_width();
    gallery_reset_float(app, ui);

    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(lang, "Mapas", "Maps")).font(fid(28.0, FONT_BOLD)).color(col(p.text_primary)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(list) = view_capsule(ui, &p, app.map_gallery_list) { app.map_gallery_list = list; }
        });
    });
    ui.add_space(10.0);

    // Barra de búsqueda en cápsula con lupa vectorial + botón Ir (deshabilitado vacío).
    let mut search_changed = false;
    ui.horizontal(|ui| {
        let sw = 392.0_f32.min((avail - 90.0).max(160.0));
        let (srect, sresp) = ui.allocate_exact_size(Vec2::new(sw, 40.0), Sense::hover());
        let sp = ui.painter_at(srect);
        sp.rect_filled(srect, 20.0, col(p.surface_alt));
        if sresp.hovered() {
            sp.rect_stroke(srect, 20.0, Stroke::new(1.0_f32, Color32::from_white_alpha(34)), egui::StrokeKind::Inside);
        }
        let mc = Pos2::new(srect.left() + 21.0, srect.center().y - 1.0);
        sp.circle_stroke(mc, 5.4, Stroke::new(1.5_f32, col(p.text_muted)));
        sp.line_segment([mc + Vec2::new(4.0, 4.0), mc + Vec2::new(8.2, 8.2)], Stroke::new(1.7_f32, col(p.text_muted)));
        let inner = Rect::from_min_max(Pos2::new(srect.left() + 39.0, srect.top()), Pos2::new(srect.right() - 12.0, srect.bottom()));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
        let te = child.add(
            egui::TextEdit::singleline(&mut app.map_gallery_search)
                .hint_text(RichText::new(tr(lang, "Buscar", "Search")).font(fid(13.0, FONT_SEMI)).color(col(p.text_muted)))
                .font(fid(13.0, FONT_SEMI))
                .frame(false)
                .desired_width(inner.width())
                .margin(egui::Margin::symmetric(0, 0)),
        );
        search_changed = te.changed();
        ui.add_space(8.0);
        let has_q = !app.map_gallery_search.trim().is_empty();
        let (ir, iresp) = ui.allocate_exact_size(Vec2::new(40.0, 40.0), if has_q { Sense::click() } else { Sense::hover() });
        let ip = ui.painter_at(ir);
        let ifill = if has_q { if iresp.hovered() { Color32::from_rgb(244, 247, 250) } else { Color32::from_rgb(224, 228, 234) } } else { col(p.surface_alt) };
        let ifg = if has_q { Color32::from_rgb(22, 24, 28) } else { Color32::from_rgba_unmultiplied(150, 156, 166, 150) };
        ip.rect_filled(ir, 20.0, ifill);
        let ig = ip.layout_no_wrap(tr(lang, "Ir", "Go").to_string(), fid(12.5, FONT_BOLD), ifg);
        ip.galley(Pos2::new(ir.center().x - ig.size().x * 0.5, ir.center().y - ig.size().y * 0.5), ig, ifg);
        if has_q && iresp.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
        if has_q && iresp.clicked() { search_changed = true; }
    });
    ui.add_space(10.0);

    // Filtros y orden: dos tracks segmentados en cápsula con iconos y separador.
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let filter_items: [(u8, &str); 4] = [
            (0, tr(lang, "Todos", "All")),
            (1, tr(lang, "Favoritos", "Favorites")),
            (2, tr(lang, "Teletransportación", "Teleport")),
            (3, tr(lang, "Posición en vivo", "Live position")),
        ];
        if let Some(i) = seg_track(ui, &p, "crox_map_filter_seg", &filter_items, app.map_gallery_filter as usize) {
            app.map_gallery_filter = i as u8;
        }
        ui.add_space(16.0);
        let (sep, _) = ui.allocate_exact_size(Vec2::new(1.0, 22.0), Sense::hover());
        ui.painter().rect_filled(sep, 0.0, Color32::from_white_alpha(34));
        ui.add_space(14.0);
        ui.label(RichText::new(tr(lang, "Ordenar por", "Sort by")).font(fid(11.8, FONT_SEMI)).color(col(p.text_primary)));
        ui.add_space(12.0);
        let sort_items: [(u8, &str); 3] = [
            (255, tr(lang, "Populares", "Popular")),
            (255, tr(lang, "Jugado recientemente", "Recently played")),
            (255, "A-Z"),
        ];
        if let Some(i) = seg_track(ui, &p, "crox_map_sort_seg", &sort_items, app.map_gallery_sort as usize) {
            app.map_gallery_sort = i as u8;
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
            ui.set_width((avail - 44.0).max(120.0));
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
    // Floor width and zero out horizontal item_spacing inside rows so right cards never clip.
    let card_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).floor().max(220.0);
    let mut fav_toggle: Option<(String, bool)> = None;
    let mut open_game: Option<String> = None;

    if app.map_gallery_list {
        for g in &games {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail, 78.0), Sense::click());
            let painter = ui.painter_at(rect);
            let hovered = resp.hovered();
            let row_bg = if hovered { col(p.surface_hover) } else { col(p.surface) };
            painter.rect_filled(rect, 14.0, row_bg);
            painter.rect_stroke(rect, 14.0, Stroke::new(1.0_f32, col(p.border)), egui::StrokeKind::Inside);
            let aid = appid(g);
            let thumb = Rect::from_min_size(rect.min + Vec2::new(12.0, 10.0), Vec2::new(116.0, 58.0));
            paint_tactical_map(&painter, thumb, thumb, aid, 0, true, 10.0);
            paint_rounded_mask(&painter, thumb, 10.0, row_bg);
            let title_max_w = (rect.width() - 144.0 - 54.0).max(80.0);
            let tg = truncated_galley(&painter, &g.title, fid(16.0, FONT_BOLD), col(p.text_primary), title_max_w);
            painter.galley(Pos2::new(rect.left() + 144.0, rect.center().y - 9.0 - tg.size().y * 0.5), tg, col(p.text_primary));
            let meta = format!("{} {}  ·  {} {}", map_names(g).len(), tr(lang, "mapas", "maps"), build_pois(aid, 0, lang).len(), tr(lang, "pines base", "base pins"));
            painter.text(Pos2::new(rect.left() + 144.0, rect.center().y + 12.0), Align2::LEFT_CENTER, meta, fid(11.2, FONT_SEMI), col(p.text_muted));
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
                ui.spacing_mut().item_spacing.x = 0.0;
                for j in 0..cols {
                    let gi = idx + j;
                    if gi >= games.len() { break; }
                    if j > 0 { ui.add_space(gap); }
                    let g = &games[gi];
                    let (clicked, faved) = render_gallery_card(ui, app, &p, lang, g, card_w, true);
                    if faved { fav_toggle = Some((g.id.clone(), !g.favorite)); } else if clicked { open_game = Some(g.id.clone()); }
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
                ui.spacing_mut().item_spacing.x = 0.0;
                for j in 0..cols {
                    let gi = idx + j;
                    if gi >= extras.len() { break; }
                    if j > 0 { ui.add_space(gap); }
                    let g = &extras[gi];
                    let (clicked, faved) = render_gallery_card(ui, app, &p, lang, g, card_w, true);
                    if faved { fav_toggle = Some((g.id.clone(), !g.favorite)); } else if clicked { extra_open = Some(g.id.clone()); }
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

fn paint_pin(painter: &egui::Painter, pos: Pos2, rgb: [u8; 3], radius: f32, found: bool, selected: bool, diamond: bool) {
    let fill_a = if found { 72u8 } else if selected { 255u8 } else { 228u8 };
    let outline_a = if found { 115u8 } else { 225u8 };
    let fill = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], fill_a);
    let outline = Color32::from_rgba_unmultiplied(8, 12, 18, outline_a);
    let shadow = Color32::from_rgba_unmultiplied(4, 8, 14, if found { 36 } else { 92 });
    if diamond {
        let rx = radius * 1.06;
        let ry = radius * 1.28;
        let s_pts = vec![pos + Vec2::new(0.0, -ry + 0.9), pos + Vec2::new(rx, 0.9), pos + Vec2::new(0.0, ry + 0.9), pos + Vec2::new(-rx, 0.9)];
        painter.add(egui::Shape::convex_polygon(s_pts, shadow, Stroke::NONE));
        let pts = vec![pos + Vec2::new(0.0, -ry), pos + Vec2::new(rx, 0.0), pos + Vec2::new(0.0, ry), pos + Vec2::new(-rx, 0.0)];
        painter.add(egui::Shape::convex_polygon(pts, fill, Stroke::new(1.0_f32, outline)));
        painter.circle_filled(pos, radius * 0.28, Color32::from_rgba_unmultiplied(255, 255, 255, if found { 55 } else { 190 }));
    } else {
        painter.circle_filled(pos + Vec2::new(0.0, 0.9), radius + 0.5, shadow);
        painter.circle_filled(pos, radius, fill);
        painter.circle_stroke(pos, radius, Stroke::new(1.0_f32, outline));
        if !found {
            painter.circle_filled(pos, radius * 0.26, Color32::from_rgba_unmultiplied(255, 255, 255, 165));
        }
    }
    if selected {
        painter.circle_stroke(pos, radius + 3.8, Stroke::new(1.8_f32, Color32::WHITE));
        painter.circle_stroke(pos, radius + 6.4, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 110)));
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
    let count_str = count.to_string();
    let label_max_w = (rect.width() - 27.0 - 40.0).max(40.0);
    let lg = truncated_galley(&painter, label, fid(if small { 11.4 } else { 12.2 }, FONT_SEMI), col(p.text_primary), label_max_w);
    painter.galley(Pos2::new(rect.left() + 27.0, rect.center().y - lg.size().y * 0.5), lg, col(p.text_primary));
    painter.text(Pos2::new(rect.right() - 6.0, rect.center().y), Align2::RIGHT_CENTER, count_str, fid(11.5, FONT_BOLD), col(p.text_primary));
    if hovered { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    resp.clicked()
}

fn section_caption(ui: &mut Ui, text: &str, p: &ThemePalette) {
    ui.add_space(8.0);
    ui.label(RichText::new(text).font(fid(10.1, FONT_BOLD)).color(col(p.text_muted)));
    ui.add_space(2.0);
}

fn clamp_pan(pan: Vec2, w: f32, h: f32, zoom: f32) -> Vec2 {
    let max_x = ((w * (zoom - 1.0)) * 0.5 + 48.0).max(0.0);
    let max_y = ((h * (zoom - 1.0)) * 0.5 + 48.0).max(0.0);
    Vec2::new(pan.x.clamp(-max_x, max_x), pan.y.clamp(-max_y, max_y))
}

fn render_explorer(app: &mut CroxApp, ui: &mut Ui) {
    let p = app.palette();
    let lang = app.lang();
    let game = match app.state.find_game(&app.selected_map_game).cloned() { Some(g) => g, None => { app.map_explorer = false; return; } };
    let aid = appid(&game);
    let maps = map_names(&game);
    let selected_map = app.map_selected_map.min(maps.len().saturating_sub(1));
    let pois = build_pois(aid, selected_map, lang);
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
    let ctrl_w = if narrow { avail_w } else if avail_w > 980.0 { 312.0_f32 } else { 304.0_f32 };

    // Cabecera.
    let embedded = matches!(app.route, Route::Game(_));
    let mut go_back = false;
    ui.horizontal(|ui| {
        if embedded {
            if chip(ui, &p, tr(lang, "← Volver a la ficha", "← Back to game"), false) { go_back = true; }
            ui.add_space(6.0);
            if game.steam_app_id.is_some() { badge(ui, tr(lang, "EXPLORADOR", "EXPLORER"), col(p.accent_soft), col(p.accent)); }
        } else {
            if chip(ui, &p, tr(lang, "← Volver a Mapas", "← Back to Maps"), false) { go_back = true; }
            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new(&game.title).font(fid(19.0, FONT_BOLD)).color(col(p.text_primary))).truncate());
            if game.steam_app_id.is_some() { badge(ui, tr(lang, "EXPLORADOR", "EXPLORER"), col(p.accent_soft), col(p.accent)); }
        }
    });
    if go_back {
        app.map_explorer = false;
        if embedded { app.game_tab = GameTab::Customize; }
        return;
    }
    ui.add_space(10.0);

    macro_rules! controls_ui { () => { |app: &mut CroxApp, ui: &mut Ui| {
        let frame = egui::Frame::new().fill(col(p.surface)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(16)).inner_margin(egui::Margin::same(12));
        frame.show(ui, |ui| {
            let inner_ctrl_w = (ctrl_w - 24.0).max(160.0);
            ui.set_width(inner_ctrl_w);
            ui.set_max_width(inner_ctrl_w);
            egui::ScrollArea::vertical().id_salt("crox_map_ctrl_scroll").max_width(inner_ctrl_w).max_height(if narrow { 340.0_f32 } else { map_h - 24.0 }).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(inner_ctrl_w);
                ui.set_max_width(inner_ctrl_w);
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
                // Buscador de pines en cápsula con lupa vectorial (sin emoji).
                let (srect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::hover());
                let sp = ui.painter_at(srect);
                sp.rect_filled(srect, 10.0, col(p.surface_alt));
                let mc = Pos2::new(srect.left() + 18.0, srect.center().y - 1.0);
                sp.circle_stroke(mc, 4.8, Stroke::new(1.5_f32, col(p.text_muted)));
                sp.line_segment([mc + Vec2::new(3.6, 3.6), mc + Vec2::new(7.4, 7.4)], Stroke::new(1.6_f32, col(p.text_muted)));
                let inner = Rect::from_min_max(Pos2::new(srect.left() + 34.0, srect.top()), Pos2::new(srect.right() - 10.0, srect.bottom()));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
                let _search = child.add(
                    egui::TextEdit::singleline(&mut search_buf)
                        .hint_text(RichText::new(tr(lang, "Buscar pines", "Search pins")).font(fid(11.8, FONT_SEMI)).color(col(p.text_muted)))
                        .font(fid(11.8, FONT_SEMI))
                        .frame(false)
                        .desired_width(inner.width())
                        .margin(egui::Margin::symmetric(0, 0)),
                );
                ui.add_space(10.0);
                // Progreso de descubrimiento.
                egui::Frame::new().fill(col(p.surface_alt)).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("◆  {}", tr(lang, "PROGRESO DE DESCUBRIMIENTO", "DISCOVERY PROGRESS"))).font(fid(10.0, FONT_BOLD)).color(col(p.accent)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} / {}", found_count, total)).font(fid(12.2, FONT_BOLD)).color(col(p.text_primary)));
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
                        .selected_text(RichText::new(format!("{}  ·  {}", tr(lang, "ELEGIR MAPA", "CHOOSE MAP"), maps[selected_map])).font(fid(12.0, FONT_BOLD)).color(col(p.text_primary)))
                        .width(ui.available_width() - 4.0)
                        .show_ui(ui, |ui| {
                            for (i, name) in maps.iter().enumerate() {
                                if ui.selectable_label(i == selected_map, *name).clicked() { acts.push(Act::SetMap(i)); }
                            }
                        });
                });
                ui.add_space(8.0);
                // Modos de visualización (iconos vectoriales + etiquetas limpias sin recortar).
                ui.horizontal(|ui| {
                    let gap = 6.0_f32;
                    ui.spacing_mut().item_spacing.x = gap;
                    let w = ((ui.available_width() - gap * 2.0) / 3.0).floor().max(64.0);
                    let labels = [
                        tr(lang, "OCULTAR", "HIDE"),
                        tr(lang, "TELETRANSPORTAR", "TELEPORT"),
                        tr(lang, "SIN HALLAR", "UNFOUND"),
                    ];
                    for (i, txt) in labels.iter().enumerate() {
                        let active = match i { 0 => hide_all, 1 => mode == 1 && !hide_all, _ => mode == 2 && !hide_all };
                        if mode_button(ui, &p, w, 52.0, i as u8, txt, active) {
                            match i { 0 => acts.push(Act::ToggleHideAll), 1 => acts.push(Act::ToggleMode(1)), _ => acts.push(Act::ToggleMode(2)) }
                        }
                    }
                });
                ui.add_space(8.0);
                // Listas de verificación.
                let real_pct = if total > 0 { ((found_count as f32 / total as f32) * 100.0).round() as u32 } else { 0 };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr(lang, "Listas de verificación", "Checklists")).font(fid(12.6, FONT_BOLD)).color(col(p.text_primary)));
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("{real_pct}%")).font(fid(12.0, FONT_BOLD)).color(col(p.text_muted)));
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let (dr, _) = ui.allocate_exact_size(Vec2::new(9.0, 9.0), Sense::hover());
                    ui.painter().rect_filled(dr, 2.5, col(p.accent));
                    ui.label(RichText::new(tr(lang, "Color = categoría · número = cantidad", "Color = category · number = count")).font(fid(9.4, FONT_SEMI)).color(col(p.text_muted)));
                });
                ui.add_space(2.0);
                if hidden_count > 0 {
                    let hidden_txt = if hidden_count == 1 {
                        tr(lang, "1 categoría oculta", "1 hidden category").to_string()
                    } else {
                        format!("{} {}", hidden_count, tr(lang, "categorías ocultas", "hidden categories"))
                    };
                    ui.label(RichText::new(hidden_txt).font(fid(10.5, FONT_SEMI)).color(col(p.text_muted)));
                }
                // Mis pines.
                section_caption(ui, tr(lang, "MIS PINES", "MY PINS"), &p);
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
                                ui.label(RichText::new("●").font(fid(12.0, FONT_BOLD)).color(Color32::from_rgb(c.rgb[0], c.rgb[1], c.rgb[2])));
                                ui.add(egui::Label::new(RichText::new(&poi.label).font(fid(12.8, FONT_BOLD)).color(col(p.text_primary))).truncate());
                            });
                            ui.label(RichText::new(format!("{} · {:.0} %, {:.0} %", tr(lang, c.es, c.en), poi.x * 100.0, poi.y * 100.0)).font(fid(10.8, FONT_SEMI)).color(col(p.text_muted)));
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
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
                            ui.add(egui::Label::new(RichText::new(&pin.label).font(fid(11.0, FONT_SEMI)).color(col(p.text_primary))).truncate());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.add(egui::Button::new(RichText::new("×").size(12.5).color(col(p.text_muted))).frame(false)).clicked() { acts.push(Act::DeletePin(pin.id.clone())); }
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
        let img_rect = Rect::from_center_size(rect.center() + pan, Vec2::new(w * zoom, h * zoom));
        // Rich vector tactical map background (sharp at every zoom level).
        paint_tactical_map(&painter, rect, img_rect, aid, selected_map, false, 16.0);
        // Subtle top and bottom vignette for crisp HUD readability.
        for k in 0..8 {
            let t = 1.0 - (k as f32 / 7.0);
            let a_top = (t * 44.0) as u8;
            let a_bot = (t * 58.0) as u8;
            painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), rect.top() + k as f32 * 5.0), Pos2::new(rect.right(), rect.top() + (k + 1) as f32 * 5.0)), 0.0, Color32::from_black_alpha(a_top));
            painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - (k + 1) as f32 * 6.0), Pos2::new(rect.right(), rect.bottom() - k as f32 * 6.0)), 0.0, Color32::from_black_alpha(a_bot));
        }
        // Interacción de cámara.
        if resp.dragged() {
            pan = clamp_pan(pan + resp.drag_delta(), w, h, zoom);
        }
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.01 {
                let old = zoom;
                zoom = (zoom * (1.0 + scroll * 0.0017)).clamp(1.0, 4.5);
                if (zoom - old).abs() > 0.0001 {
                    // Mantener el punto bajo el cursor estable al hacer zoom con rueda.
                    let anchor = ui.input(|i| i.pointer.hover_pos()).unwrap_or(rect.center()) - rect.center();
                    let f = zoom / old;
                    pan = clamp_pan(anchor - (anchor - pan) * f, w, h, zoom);
                }
            }
        }
        // Calcular y pintar POIs visibles en orden táctico (encontrados -> normales -> diamantes -> seleccionado).
        let q = search_buf.trim().to_lowercase();
        let origin = rect.center() + pan;
        let w2s = |x: f32, y: f32| -> Pos2 { Pos2::new(origin.x + (x - 0.5) * w * zoom, origin.y + (y - 0.5) * h * zoom) };
        let pin_clip = rect.shrink(6.0);
        let base_r = (4.2 + (zoom - 1.0) * 0.65).clamp(4.2, 6.2);
        let mut hit: Vec<(Pos2, String, bool)> = Vec::new();
        let mut layer_found: Vec<(Pos2, [u8; 3], bool)> = Vec::new();
        let mut layer_normal: Vec<(Pos2, [u8; 3])> = Vec::new();
        let mut layer_diamond: Vec<(Pos2, [u8; 3])> = Vec::new();
        let mut selected_draw: Option<(Pos2, [u8; 3], bool, bool)> = None;
        let mut visible_pois = 0usize;
        if !hide_all {
            for poi in &pois {
                let c = &CATEGORIES[poi.cat];
                if hidden_cats.contains(c.key) { continue; }
                let is_found = app.state.map_found.contains(&poi.id);
                if mode == 1 && !poi.teleport { continue; }
                if mode == 2 && is_found { continue; }
                if !q.is_empty() {
                    let hay_es = c.es.to_lowercase(); let hay_en = c.en.to_lowercase(); let hay_label = poi.label.to_lowercase();
                    if !hay_es.contains(&q) && !hay_en.contains(&q) && !hay_label.contains(&q) { continue; }
                }
                let pos = w2s(poi.x, poi.y);
                if !pin_clip.contains(pos) { continue; }
                visible_pois += 1;
                let diamond = is_diamond_cat(c.key, poi.teleport);
                let selected = app.map_selected_poi.as_deref() == Some(poi.id.as_str());
                if selected {
                    selected_draw = Some((pos, c.rgb, is_found, diamond));
                } else if is_found {
                    layer_found.push((pos, c.rgb, diamond));
                } else if diamond {
                    layer_diamond.push((pos, c.rgb));
                } else {
                    layer_normal.push((pos, c.rgb));
                }
                hit.push((pos, poi.id.clone(), false));
            }
        }
        for (pos, rgb, diamond) in layer_found {
            paint_pin(&painter, pos, rgb, (base_r - 0.4).max(3.6), true, false, diamond);
        }
        for (pos, rgb) in layer_normal {
            paint_pin(&painter, pos, rgb, base_r, false, false, false);
        }
        for (pos, rgb) in layer_diamond {
            paint_pin(&painter, pos, rgb, (base_r + 0.35).min(6.4), false, false, true);
        }
        // Mis pines guardados.
        if !hide_all && !hidden_cats.contains("__pins") {
            for pin in &saved_pins {
                let pos = w2s(pin.x, pin.y);
                if !pin_clip.contains(pos) { continue; }
                let selected = app.selected_pin_id.as_deref() == Some(pin.id.as_str());
                paint_pin(&painter, pos, p.accent, 5.2, false, selected, true);
                hit.push((pos, format!("userpin:{}", pin.id), true));
            }
        }
        if let Some((pos, rgb, is_found, diamond)) = selected_draw {
            paint_pin(&painter, pos, rgb, (base_r + 0.8).min(6.8), is_found, true, diamond);
        }
        // Clic en un pin (el más cercano en 13 px) o vacío para deseleccionar.
        if resp.clicked() {
            if let Some(ptr) = resp.interact_pointer_pos() {
                let mut best: Option<(f32, String, bool)> = None;
                for (pos, id, user) in &hit {
                    let d = pos.distance(ptr);
                    if d <= 13.0 && best.as_ref().map(|b| d < b.0).unwrap_or(true) { best = Some((d, id.clone(), *user)); }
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
                    let max_w = (rect.width() - 44.0).max(40.0);
                    let galley = truncated_galley(&painter, &text, fid(11.2, FONT_BOLD), Color32::WHITE, max_w);
                    let tw = galley.size().x;
                    let x_max = (rect.right() - tw - 22.0).max(rect.left() + 6.0);
                    let lrect = Rect::from_min_size(Pos2::new((pos.x - tw / 2.0 - 8.0).clamp(rect.left() + 6.0, x_max), (pos.y - 40.0).max(rect.top() + 44.0)), Vec2::new(tw + 16.0, 26.0));
                    painter.rect_filled(lrect, 8.0, Color32::from_rgba_unmultiplied(10, 15, 24, 240));
                    painter.rect_stroke(lrect, 8.0, Stroke::new(1.0_f32, Color32::from_rgb(c.rgb[0], c.rgb[1], c.rgb[2])), egui::StrokeKind::Inside);
                    painter.galley(lrect.min + Vec2::new(8.0, 5.0), galley, Color32::WHITE);
                }
            }
        }
        // HUD superior izquierdo.
        let hud1 = format!("{}  ·  {}", tr(lang, "MAPA TÁCTICO", "TACTICAL MAP"), maps[selected_map]);
        let hud2 = format!("{}  ·  {} {} / {} {}", game.title, visible_pois, tr(lang, "visibles", "visible"), total, tr(lang, "totales", "total"));
        let hud_text_max = (w - 110.0).max(90.0);
        let g1 = truncated_galley(&painter, &hud1, fid(10.3, FONT_BOLD), Color32::from_rgb(235, 242, 250), hud_text_max);
        let g2 = truncated_galley(&painter, &hud2, fid(10.6, FONT_SEMI), Color32::from_rgb(178, 195, 214), hud_text_max);
        let hud_w = (g1.size().x.max(g2.size().x) + 24.0).min((w - 86.0).max(120.0));
        let hud_rect = Rect::from_min_size(rect.min + Vec2::new(14.0, 14.0), Vec2::new(hud_w, 46.0));
        painter.rect_filled(hud_rect, 10.0, Color32::from_rgba_unmultiplied(10, 15, 22, 212));
        painter.rect_stroke(hud_rect, 10.0, Stroke::new(1.0_f32, Color32::from_white_alpha(24)), egui::StrokeKind::Inside);
        painter.galley(hud_rect.min + Vec2::new(12.0, 8.0), g1, Color32::WHITE);
        painter.galley(hud_rect.min + Vec2::new(12.0, 25.0), g2, Color32::WHITE);
        // Brújula minimalista arriba a la derecha.
        let cc = Pos2::new(rect.right() - 34.0, rect.top() + 34.0);
        painter.circle_filled(cc, 17.0, Color32::from_rgba_unmultiplied(10, 15, 22, 212));
        painter.circle_stroke(cc, 17.0, Stroke::new(1.0_f32, Color32::from_white_alpha(48)));
        painter.text(cc + Vec2::new(0.0, -8.5), Align2::CENTER_CENTER, "N", fid(9.0, FONT_BOLD), col(p.accent));
        painter.line_segment([cc + Vec2::new(0.0, -2.0), cc + Vec2::new(-3.2, 7.0)], Stroke::new(1.4_f32, Color32::from_rgb(240, 246, 252)));
        painter.line_segment([cc + Vec2::new(0.0, -2.0), cc + Vec2::new(3.2, 7.0)], Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(240, 246, 252, 120)));
        // Botones flotantes zoom + / − / reset.
        let bx = rect.right() - 30.0;
        let by = rect.bottom() - 32.0;
        for (i, (icon, act)) in [("+", 1), ("−", 2), ("◎", 3)].into_iter().enumerate() {
            let center = Pos2::new(bx, by - 42.0 * i as f32);
            let br = Rect::from_center_size(center, Vec2::splat(36.0));
            let id = ui.make_persistent_id(("crox_map_zoom_btn", aid, selected_map, i));
            let response = ui.interact(br, id, Sense::click());
            let hovered = response.hovered();
            painter.circle_filled(center, 18.0, if hovered { Color32::from_rgb(238, 242, 248) } else { Color32::from_rgba_unmultiplied(12, 17, 24, 224) });
            painter.circle_stroke(center, 18.0, Stroke::new(1.0_f32, Color32::from_white_alpha(46)));
            painter.text(center, Align2::CENTER_CENTER, icon, fid(18.0, FONT_BOLD), if hovered { Color32::from_rgb(14, 18, 24) } else { Color32::from_rgb(235, 242, 250) });
            if hovered { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
            if response.clicked() {
                match act { 1 => { view_delta = 1.25; }, 2 => { view_delta = 0.8; }, _ => { acts.push(Act::Reset); } }
            }
        }
        // Escala / ayuda inferior izquierda en cápsula sutil.
        let hint = format!("{}  ·  {}  ·  {} %", maps[selected_map], tr(lang, "Rueda: zoom  ·  Arrastrar: mover", "Wheel: zoom  ·  Drag: pan"), (zoom * 100.0).round() as u32);
        let hint_max = (w - 94.0).max(60.0);
        let hg = truncated_galley(&painter, &hint, fid(9.8, FONT_SEMI), Color32::from_rgba_unmultiplied(212, 222, 236, 220), hint_max);
        let hrect = Rect::from_min_size(Pos2::new(rect.left() + 14.0, rect.bottom() - 34.0), Vec2::new(hg.size().x + 18.0, 22.0));
        painter.rect_filled(hrect, 8.0, Color32::from_rgba_unmultiplied(10, 15, 22, 200));
        painter.rect_stroke(hrect, 8.0, Stroke::new(1.0_f32, Color32::from_white_alpha(20)), egui::StrokeKind::Inside);
        painter.galley(Pos2::new(hrect.left() + 9.0, hrect.center().y - hg.size().y * 0.5), hg, Color32::WHITE);
        // Clean rounded corner mask + canvas border.
        paint_rounded_mask(&painter, rect, 16.0, col(p.canvas));
        painter.rect_stroke(rect, 16.0, Stroke::new(1.0_f32, Color32::from_white_alpha(28)), egui::StrokeKind::Inside);
    } }; }

    let map_w = if narrow { avail_w.max(200.0) } else { (avail_w - ctrl_w - 16.0).max(260.0) };
    if narrow {
        ui.allocate_ui_with_layout(Vec2::new(ctrl_w, map_h + 2.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(ctrl_w);
            ui.set_max_width(ctrl_w);
            controls_ui!()(app, ui);
        });
        ui.add_space(12.0);
        { map_ui!()(app, ui, map_w, map_h); }
    } else {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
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
    let new_zoom = (zoom * view_delta).clamp(1.0, 4.5);
    if (view_delta - 1.0).abs() > 0.0001 && zoom > 0.001 {
        let scale = new_zoom / zoom;
        app.map_pan = clamp_pan(pan * scale, map_w, map_h, new_zoom);
    } else {
        app.map_pan = clamp_pan(pan, map_w, map_h, new_zoom);
    }
    app.map_zoom = new_zoom;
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
                        let target_zoom = app.map_zoom.max(1.6);
                        let target = Vec2::new((0.5 - poi.x) * map_w * target_zoom, (0.5 - poi.y) * map_h * target_zoom);
                        app.map_zoom = target_zoom;
                        app.map_pan = clamp_pan(target, map_w, map_h, target_zoom);
                    }
                }
            }
        }
    }
}
