use std::collections::HashSet;

use crox_core::model::{ModCategory, ModEntry, ModKind};
use crox_process::AudioCue;
use egui::{
    pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder,
};

use crate::app::{CroxApp, GameTab, Route};
use crate::ui::{fid, truncated_galley, FONT_BOLD, FONT_EXTRA, FONT_SEMI};

const WHITE: Color32 = Color32::from_rgb(248, 249, 251);
const CYAN: Color32 = Color32::from_rgb(58, 214, 218);
const INK: Color32 = Color32::from_rgb(20, 23, 28);
const YELLOW: Color32 = Color32::from_rgb(236, 255, 24);

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn cover_uv(src_w: f32, src_h: f32, target_ratio: f32) -> Rect {
    let src_ratio = src_w / src_h;
    if src_ratio > target_ratio {
        let w = target_ratio / src_ratio;
        Rect::from_min_max(pos2((1.0 - w) * 0.5, 0.0), pos2((1.0 + w) * 0.5, 1.0))
    } else {
        let h = src_ratio / target_ratio;
        Rect::from_min_max(pos2(0.0, (1.0 - h) * 0.5), pos2(1.0, (1.0 + h) * 0.5))
    }
}

fn mesh_rect(painter: &egui::Painter, rect: Rect, top_left: Color32, top_right: Color32, bottom_right: Color32, bottom_left: Color32) {
    let mut mesh = egui::Mesh::default();
    let base = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.left_top(), top_left);
    mesh.colored_vertex(rect.right_top(), top_right);
    mesh.colored_vertex(rect.right_bottom(), bottom_right);
    mesh.colored_vertex(rect.left_bottom(), bottom_left);
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base, base + 2, base + 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn vertical_gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    mesh_rect(painter, rect, top, top, bottom, bottom);
}

/// Artwork behind the whole game page: top bar and sidebar are translucent over it.
pub fn paint_background(app: &CroxApp, ctx: &egui::Context) {
    let Route::Game(id) = &app.route else { return };
    let Some(game) = app.state.find_game(id) else { return };
    let screen = ctx.screen_rect();
    // Paint into the same background layer used by egui panels, before they are added.
    // A separate Background-order layer could sort above the top bar and sidebar.
    let painter = ctx.layer_painter(egui::LayerId::background());
    painter.rect_filled(screen, 0.0, Color32::from_rgb(24, 27, 32));
    let accent = Color32::from_rgb(
        game.accent_rgb[0],
        game.accent_rgb[1],
        game.accent_rgb[2],
    );
    let ratio = screen.width() / screen.height().max(1.0);
    if game.mods.is_empty() {
        if let Some(tid) = game.steam_app_id.and_then(|a| app.art.cover(a)) {
            let cw = (screen.width() * 0.56).min(900.0);
            let ch = cw * 215.0 / 460.0;
            let dst = Rect::from_min_size(pos2(screen.right() - cw, screen.top() + 120.0), vec2(cw, ch));
            painter.image(tid, dst, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::from_white_alpha(235));
        }
        vertical_gradient(&painter, screen, rgba(12, 15, 22, 205), rgba(9, 11, 16, 252));
        return;
    }
    let detail = game.steam_app_id.and_then(|a| app.art.detail(a));
    let tid = detail.or_else(|| game.steam_app_id.and_then(|a| app.art.row(a)));
    if let Some(tid) = tid {
        let uv = if detail.is_some() {
            cover_uv(1280.0, 413.0, ratio)
        } else {
            cover_uv(396.0, 188.0, ratio)
        };
        painter.image(tid, screen, uv, Color32::WHITE);
    } else {
        painter.rect_filled(
            Rect::from_min_size(screen.min, vec2(screen.width() * 0.6, screen.height() * 0.65)),
            0.0,
            rgba(accent.r(), accent.g(), accent.b(), 55),
        );
        painter.rect_filled(
            Rect::from_min_size(
                pos2(screen.left() + screen.width() * 0.42, screen.top() + 30.0),
                vec2(screen.width() * 0.45, screen.height() * 0.48),
            ),
            0.0,
            rgba(74, 105, 150, 70),
        );
    }
    // Smooth single-mesh gradients (no band overlap => no scanline artifacts).
    let top_rect = Rect::from_min_max(screen.min, pos2(screen.right(), screen.top() + screen.height() * 0.52));
    vertical_gradient(&painter, top_rect, rgba(17, 20, 26, 196), rgba(17, 20, 26, 34));

    let left_rect = Rect::from_min_max(pos2(screen.left(), screen.top() + 56.0), pos2(screen.left() + 340.0, screen.bottom()));
    mesh_rect(&painter, left_rect, rgba(15, 18, 23, 214), rgba(15, 18, 23, 0), rgba(15, 18, 23, 0), rgba(15, 18, 23, 214));

    let y_start = screen.top() + screen.height() * 0.34;
    let bottom_rect = Rect::from_min_max(pos2(screen.left(), y_start), screen.max);
    vertical_gradient(&painter, bottom_rect, rgba(20, 23, 29, 0), rgba(20, 23, 29, 250));
}

fn draw_play(p: &egui::Painter, c: Pos2, color: Color32, size: f32) {
    p.add(egui::Shape::convex_polygon(
        vec![
            pos2(c.x - size * 0.35, c.y - size * 0.5),
            pos2(c.x + size * 0.55, c.y),
            pos2(c.x - size * 0.35, c.y + size * 0.5),
        ],
        color,
        Stroke::NONE,
    ));
}

fn draw_chevron(p: &egui::Painter, c: Pos2, down: bool, color: Color32, half: f32) {
    let pts = if down {
        vec![
            pos2(c.x - half, c.y - half * 0.35),
            pos2(c.x, c.y + half * 0.55),
            pos2(c.x + half, c.y - half * 0.35),
        ]
    } else {
        vec![
            pos2(c.x - half, c.y + half * 0.35),
            pos2(c.x, c.y - half * 0.55),
            pos2(c.x + half, c.y + half * 0.35),
        ]
    };
    p.add(egui::Shape::line(pts, Stroke::new(1.8_f32, color)));
}

fn draw_star(p: &egui::Painter, c: Pos2, r: f32, color: Color32, filled: bool) {
    let mut pts = Vec::new();
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rad = if i % 2 == 0 { r } else { r * 0.45 };
        pts.push(pos2(c.x + a.cos() * rad, c.y + a.sin() * rad));
    }
    if filled {
        p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
    } else {
        let mut closed = pts.clone();
        closed.push(pts[0]);
        p.add(egui::Shape::line(closed, Stroke::new(1.5_f32, color)));
    }
}

fn draw_bell(p: &egui::Painter, c: Pos2, color: Color32) {
    let pts = vec![
        pos2(c.x - 5.2, c.y + 4.0),
        pos2(c.x - 4.8, c.y + 1.2),
        pos2(c.x - 3.8, c.y - 2.4),
        pos2(c.x - 2.4, c.y - 4.4),
        pos2(c.x, c.y - 5.2),
        pos2(c.x + 2.4, c.y - 4.4),
        pos2(c.x + 3.8, c.y - 2.4),
        pos2(c.x + 4.8, c.y + 1.2),
        pos2(c.x + 5.2, c.y + 4.0),
    ];
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
    p.rect_filled(Rect::from_center_size(pos2(c.x, c.y + 4.4), vec2(13.0, 2.0)), 2.0, color);
    p.rect_filled(Rect::from_center_size(pos2(c.x, c.y - 6.0), vec2(3.2, 2.6)), 1.0, color);
    p.circle_filled(pos2(c.x, c.y + 6.6), 1.7, color);
}

fn draw_magnifier(p: &egui::Painter, c: Pos2, color: Color32) {
    p.circle_stroke(pos2(c.x - 1.4, c.y - 1.4), 5.0, Stroke::new(1.8_f32, color));
    p.line_segment([pos2(c.x + 2.4, c.y + 2.4), pos2(c.x + 6.0, c.y + 6.0)], Stroke::new(2.0_f32, color));
}

fn draw_grid_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let s = 5.2;
    let g = 1.8;
    let x = r.center().x - s - g * 0.5;
    let y = r.center().y - s - g * 0.5;
    for dx in [0.0, s + g] {
        for dy in [0.0, s + g] {
            p.rect_filled(Rect::from_min_size(pos2(x + dx, y + dy), vec2(s, s)), 1.5, color);
        }
    }
}

fn draw_filter_icon(p: &egui::Painter, r: Rect, color: Color32) {
    for i in 0..3 {
        let y = r.center().y - 4.0 + i as f32 * 4.0;
        let inset = i as f32 * 1.8;
        p.line_segment([pos2(r.center().x - 5.5 + inset, y), pos2(r.center().x + 5.5 - inset, y)], Stroke::new(1.7_f32, color));
        let kx = r.center().x - 2.7 + i as f32 * 2.7;
        p.circle_filled(pos2(kx, y), 1.6, color);
    }
}

fn draw_cat_icon(p: &egui::Painter, c: Pos2, cat: ModCategory, color: Color32) {
    let s = 1.6;
    match cat {
        ModCategory::Player => {
            p.circle_filled(pos2(c.x, c.y - 2.8), 2.7, color);
            p.rect_filled(Rect::from_min_size(pos2(c.x - 5.2, c.y + 0.6), vec2(10.4, 4.8)), 2.2, color);
        }
        ModCategory::Weapons => {
            p.line_segment([pos2(c.x - 6.0, c.y + 5.0), pos2(c.x + 4.6, c.y - 4.6)], Stroke::new(2.2_f32, color));
            p.line_segment([pos2(c.x + 1.2, c.y - 5.2), pos2(c.x + 6.2, c.y - 0.2)], Stroke::new(2.0_f32, color));
            p.line_segment([pos2(c.x - 5.0, c.y + 1.8), pos2(c.x - 1.8, c.y + 5.0)], Stroke::new(2.0_f32, color));
        }
        ModCategory::Combat => {
            p.line_segment([pos2(c.x - 5.5, c.y - 5.5), pos2(c.x + 5.5, c.y + 5.5)], Stroke::new(2.1_f32, color));
            p.line_segment([pos2(c.x + 5.5, c.y - 5.5), pos2(c.x - 5.5, c.y + 5.5)], Stroke::new(2.1_f32, color));
        }
        ModCategory::Enemies => {
            p.circle_stroke(c, 5.0, Stroke::new(1.8_f32, color));
            p.circle_filled(pos2(c.x - 2.0, c.y - 1.2), 1.2, color);
            p.circle_filled(pos2(c.x + 2.0, c.y - 1.2), 1.2, color);
            p.line_segment([pos2(c.x - 2.2, c.y + 2.4), pos2(c.x + 2.2, c.y + 2.4)], Stroke::new(1.4_f32, color));
        }
        ModCategory::Inventory => {
            let r = Rect::from_center_size(c, vec2(11.0, 10.0));
            p.rect_stroke(r, 2.0, Stroke::new(1.8_f32, color), StrokeKind::Inside);
            p.line_segment([pos2(c.x - 5.5, c.y - 1.2), pos2(c.x + 5.5, c.y - 1.2)], Stroke::new(1.5_f32, color));
            p.rect_stroke(Rect::from_center_size(pos2(c.x, c.y - 5.2), vec2(4.4, 3.2)), 1.0, Stroke::new(1.5_f32, color), StrokeKind::Inside);
        }
        ModCategory::Physics => {
            for i in 0..3 {
                let y = c.y - 4.2 + i as f32 * 3.8;
                p.line_segment([pos2(c.x - 5.6, y), pos2(c.x + 5.6, y)], Stroke::new(1.7_f32, color));
                p.circle_filled(pos2(c.x + [-2.5, 2.8, -0.6][i], y), 1.4, color);
            }
        }
        ModCategory::Stats => {
            let heights = [4.0, 8.0, 6.0, 10.0];
            for (i, h) in heights.iter().enumerate() {
                let x = c.x - 5.0 + i as f32 * 3.1;
                p.rect_filled(Rect::from_min_size(pos2(x, c.y + 5.0 - h), vec2(2.2, *h)), 0.8, color);
            }
        }
        ModCategory::Vehicles => {
            p.rect_filled(Rect::from_min_size(pos2(c.x - 5.8, c.y - 1.5), vec2(11.6, 4.6)), 1.8, color);
            p.rect_filled(Rect::from_min_size(pos2(c.x - 3.2, c.y - 4.6), vec2(6.2, 3.4)), 1.5, color);
            p.circle_filled(pos2(c.x - 3.4, c.y + 3.6), 1.7, color);
            p.circle_filled(pos2(c.x + 3.4, c.y + 3.6), 1.7, color);
        }
        ModCategory::Teleport => {
            p.circle_stroke(c, 5.2, Stroke::new(1.7_f32, color));
            p.line_segment([pos2(c.x, c.y - 5.2), pos2(c.x, c.y + 5.2)], Stroke::new(1.4_f32, color));
            p.line_segment([pos2(c.x - 5.2, c.y), pos2(c.x + 5.2, c.y)], Stroke::new(1.4_f32, color));
        }
        ModCategory::Game => {
            p.rect_filled(Rect::from_center_size(pos2(c.x - 3.2, c.y + 0.6), vec2(6.2, 8.8)), 2.4, color);
            p.rect_filled(Rect::from_center_size(pos2(c.x + 3.6, c.y - 0.4), vec2(5.4, 7.2)), 2.0, color);
        }
        ModCategory::Challenge => {
            let pts = vec![
                pos2(c.x - 4.2, c.y - 5.0), pos2(c.x + 4.2, c.y - 5.0), pos2(c.x + 3.0, c.y + 0.4),
                pos2(c.x, c.y + 5.2), pos2(c.x - 3.0, c.y + 0.4),
            ];
            p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
    }
    let _ = s;
}

fn draw_pin(p: &egui::Painter, r: Rect, color: Color32, filled: bool) {
    let c = r.center();
    let head = pos2(c.x, c.y - 1.8);
    if filled {
        p.circle_filled(head, 4.2, color);
        p.add(egui::Shape::convex_polygon(
            vec![pos2(c.x - 3.6, c.y + 0.2), pos2(c.x + 3.6, c.y + 0.2), pos2(c.x, c.y + 6.2)],
            color,
            Stroke::NONE,
        ));
    } else {
        p.circle_stroke(head, 3.8, Stroke::new(1.6_f32, color));
        p.line_segment([pos2(c.x, c.y + 2.0), pos2(c.x, c.y + 6.2)], Stroke::new(1.7_f32, color));
    }
}

fn draw_trash(p: &egui::Painter, r: Rect, color: Color32) {
    let c = r.center();
    p.line_segment([pos2(c.x - 5.0, c.y - 4.0), pos2(c.x + 5.0, c.y - 4.0)], Stroke::new(1.5_f32, color));
    p.line_segment([pos2(c.x - 2.0, c.y - 6.0), pos2(c.x + 2.0, c.y - 6.0)], Stroke::new(1.5_f32, color));
    p.rect_stroke(Rect::from_min_size(pos2(c.x - 4.0, c.y - 4.0), vec2(8.0, 10.0)), 1.6, Stroke::new(1.5_f32, color), StrokeKind::Inside);
    p.line_segment([pos2(c.x - 1.5, c.y - 2.2), pos2(c.x - 1.5, c.y + 4.0)], Stroke::new(1.2_f32, color));
    p.line_segment([pos2(c.x + 1.5, c.y - 2.2), pos2(c.x + 1.5, c.y + 4.0)], Stroke::new(1.2_f32, color));
}

fn draw_info(p: &egui::Painter, c: Pos2, color: Color32) {
    p.circle_filled(c, 5.6, color);
    p.circle_filled(pos2(c.x, c.y - 2.6), 1.0, INK);
    p.line_segment([pos2(c.x, c.y - 0.4), pos2(c.x, c.y + 3.2)], Stroke::new(1.5_f32, INK));
}

fn draw_bolt(p: &egui::Painter, c: Pos2, color: Color32) {
    p.add(egui::Shape::convex_polygon(
        vec![
            pos2(c.x + 1.8, c.y - 6.0),
            pos2(c.x - 3.6, c.y + 0.6),
            pos2(c.x - 0.2, c.y + 0.6),
            pos2(c.x - 2.2, c.y + 6.0),
            pos2(c.x + 4.0, c.y - 1.2),
            pos2(c.x + 0.6, c.y - 1.2),
        ],
        color,
        Stroke::NONE,
    ));
}

fn hash2(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

enum ModAction {
    Toggle(String, bool),
    Numeric(String, f32),
    ActionRun(String),
    Pin(String),
    Delete(String),
    Capture(String),
    Info(String),
}


fn ctx_button(ui: &mut Ui, p: &egui::Painter, rect: Rect, label: &str, primary: bool) -> bool {
    let resp = ui.interact(
        rect,
        ui.id().with(("gd_ctx_btn", rect.left() as i32, rect.top() as i32, label)),
        Sense::click(),
    );
    let hovered = resp.hovered();
    if primary {
        p.rect_filled(rect, 10.0, if hovered { Color32::from_rgb(246, 255, 96) } else { YELLOW });
        p.text(rect.center(), Align2::CENTER_CENTER, label, fid(12.5, FONT_BOLD), INK);
    } else {
        p.rect_filled(rect, 10.0, if hovered { rgba(255, 255, 255, 36) } else { rgba(255, 255, 255, 20) });
        p.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 26)), StrokeKind::Inside);
        p.text(rect.center(), Align2::CENTER_CENTER, label, fid(12.2, FONT_BOLD), WHITE);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Inline contextual sub-views for the game page (Mapa, Mejores momentos, Sugerencias, Sesiones).
fn render_context_tab(app: &mut CroxApp, ui: &mut Ui, game: &crox_core::model::Game, panel: Rect) {
    let lang = app.lang();
    let p = ui.painter().clone();
    p.rect_filled(panel, 14.0, rgba(17, 20, 25, 222));
    p.rect_stroke(panel, 14.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 16)), StrokeKind::Inside);
    let short = game.title.split(':').next().unwrap_or(&game.title).trim();
    let kicker = crox_core::i18n::tr(lang, "FICHA DEL JUEGO", "GAME PAGE");
    let (title, subtitle): (String, String) = match app.game_tab {
        GameTab::Map => (
            format!("{} {}", crox_core::i18n::tr(lang, "Mapa de", "Map of"), short),
            crox_core::i18n::tr(lang, "Zonas, marcadores y puntos de interés de este juego.", "Zones, markers and points of interest for this game.").to_string(),
        ),
        GameTab::Clips => (
            crox_core::i18n::tr(lang, "Mejores momentos", "Best moments").to_string(),
            crox_core::i18n::tr(lang, "Capturas y clips guardados para este juego.", "Captures and clips saved for this game.").to_string(),
        ),
        GameTab::Tools => (
            crox_core::i18n::tr(lang, "Sugerencias", "Suggestions").to_string(),
            crox_core::i18n::tr(lang, "Atajos y recomendaciones para exprimir tu perfil.", "Shortcuts and recommendations to get the most out of your profile.").to_string(),
        ),
        GameTab::Sessions => (
            crox_core::i18n::tr(lang, "Sesiones", "Sessions").to_string(),
            crox_core::i18n::tr(lang, "Historial local de partidas con este perfil.", "Local play history for this profile.").to_string(),
        ),
        GameTab::Customize => return,
    };
    p.text(pos2(panel.left() + 24.0, panel.top() + 18.0), Align2::LEFT_TOP, kicker, fid(10.0, FONT_BOLD), rgba(255, 255, 255, 125));
    p.text(pos2(panel.left() + 24.0, panel.top() + 34.0), Align2::LEFT_TOP, &title, fid(21.0, FONT_EXTRA), WHITE);
    p.text(pos2(panel.left() + 24.0, panel.top() + 64.0), Align2::LEFT_TOP, &subtitle, fid(12.0, FONT_SEMI), rgba(255, 255, 255, 150));
    p.line_segment([pos2(panel.left() + 24.0, panel.top() + 88.0), pos2(panel.right() - 24.0, panel.top() + 88.0)], Stroke::new(1.0_f32, rgba(255, 255, 255, 16)));
    let back = Rect::from_min_size(pos2(panel.right() - 24.0 - 178.0, panel.top() + 22.0), vec2(178.0, 34.0));
    if ctx_button(ui, &p, back, crox_core::i18n::tr(lang, "Volver a Personalizar", "Back to Customize"), false) {
        app.game_tab = GameTab::Customize;
    }
    let area = Rect::from_min_max(pos2(panel.left() + 24.0, panel.top() + 104.0), pos2(panel.right() - 24.0, panel.bottom() - 22.0));

    match app.game_tab {
        GameTab::Map => {
            let saved: Vec<(String, String, f32, f32)> = app.state.map_pins.iter().filter(|pin| pin.game_id == game.id).map(|pin| (pin.label.clone(), pin.category.clone(), pin.x, pin.y)).collect();
            let demo = saved.is_empty();
            let points: Vec<(String, String, f32, f32)> = if demo {
                vec![
                    ("Casa de Wrenwood".into(), crox_core::i18n::tr(lang, "Punto clave", "Key spot").into(), 0.27, 0.51),
                    ("Patio de la iglesia".into(), crox_core::i18n::tr(lang, "Misión", "Quest").into(), 0.37, 0.60),
                    ("Acceso subterráneo".into(), crox_core::i18n::tr(lang, "Botín", "Loot").into(), 0.45, 0.72),
                ]
            } else {
                saved
            };
            let pin_colors = [Color32::from_rgb(255, 114, 206), Color32::from_rgb(255, 226, 100), Color32::from_rgb(210, 130, 255), Color32::from_rgb(112, 230, 255)];
            let map_w = (area.width() * 0.6).clamp(320.0, 680.0);
            let map_rect = Rect::from_min_size(area.min, vec2(map_w, area.height()));
            p.rect_filled(map_rect, 12.0, rgba(10, 13, 18, 236));
            p.rect_stroke(map_rect, 12.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 18)), StrokeKind::Inside);
            let inner = map_rect.shrink2(vec2(10.0, 10.0));
            let seed: u32 = game.id.bytes().fold(2166136261u32, |a, b| (a ^ b as u32).wrapping_mul(16777619));
            let (cols, rows) = (28i32, 10i32);
            let cell_w = inner.width() / cols as f32;
            let cell_h = inner.height() / rows as f32;
            let clip = p.with_clip_rect(inner.shrink(2.0));
            clip.rect_filled(inner, 8.0, rgba(8, 11, 16, 255));
            for gy in 0..rows {
                for gx in 0..cols {
                    let h = hash2(gx, gy, seed);
                    let special = (gx >= 2 && gx <= 5 && gy >= 3 && gy <= 6) || (gx >= 18 && gx <= 24 && gy >= 1 && gy <= 4);
                    if special || h % 11 < 5 {
                        let shade = (h % 4) as u8;
                        let (r, g, b) = if special { (25 + shade * 5, 29 + shade * 5, 36 + shade * 6) } else { (12 + shade * 3, 15 + shade * 3, 21 + shade * 4) };
                        let cr = Rect::from_min_size(pos2(inner.left() + gx as f32 * cell_w, inner.top() + gy as f32 * cell_h), vec2(cell_w - 2.0, cell_h - 2.0));
                        clip.rect_filled(cr, 2.0, Color32::from_rgb(r, g, b));
                        if h % 7 == 0 {
                            clip.line_segment([cr.left_top() + vec2(3.0, 2.0), cr.right_top() + vec2(-3.0, 2.0)], Stroke::new(1.0_f32, rgba(125, 145, 165, 60)));
                        }
                    }
                }
            }
            for i in 0..4 {
                let y = inner.top() + inner.height() * (0.28 + i as f32 * 0.16);
                clip.line_segment([pos2(inner.left() + inner.width() * 0.16, y), pos2(inner.left() + inner.width() * 0.78, y + (i as f32 - 1.5) * 6.0)], Stroke::new(1.5_f32, rgba(95, 110, 128, 70)));
            }
            for (i, (label, _cat, px, py)) in points.iter().take(6).enumerate() {
                let mx = inner.left() + 16.0 + px.clamp(0.0, 1.0) * (inner.width() - 32.0);
                let my = inner.top() + 36.0 + py.clamp(0.0, 1.0) * (inner.height() - 56.0);
                clip.circle_filled(pos2(mx + 1.0, my + 2.0), 8.0, rgba(0, 0, 0, 110));
                draw_pin(&clip, Rect::from_center_size(pos2(mx, my), vec2(18.0, 20.0)), pin_colors[i % 4], true);
                let tag = clip.layout_no_wrap(label.clone(), fid(11.0, FONT_SEMI), WHITE);
                let tw = tag.size().x;
                let tr = Rect::from_min_size(pos2((mx - tw * 0.5).clamp(inner.left() + 6.0, inner.right() - tw - 12.0), my - 30.0), vec2(tw + 14.0, 20.0));
                clip.rect_filled(tr, 6.0, rgba(18, 22, 29, 220));
                clip.galley(pos2(tr.left() + 7.0, tr.top() + 2.0), tag, WHITE);
            }
            // CROX mark bottom-right inside the map viewport.
            let wm = Rect::from_min_size(pos2(inner.right() - 58.0, inner.bottom() - 20.0), vec2(44.0, 7.0));
            if let Some(tex) = app.art.logo.as_ref() {
                clip.image(tex.id(), wm, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), rgba(255, 255, 255, 200));
            }
            let sx = map_rect.right() + 22.0;
            let sw = (area.right() - sx).max(160.0);
            p.text(pos2(sx, area.top() + 2.0), Align2::LEFT_TOP, format!("{} ({})", crox_core::i18n::tr(lang, "Marcadores", "Markers"), points.len()), fid(14.5, FONT_BOLD), WHITE);
            let note = if demo { crox_core::i18n::tr(lang, "Zonas de interés sugeridas para este juego.", "Suggested points of interest for this game.") } else { crox_core::i18n::tr(lang, "Tus marcadores guardados en este mapa.", "Your saved markers on this map.") };
            p.text(pos2(sx, area.top() + 26.0), Align2::LEFT_TOP, note, fid(11.5, FONT_SEMI), rgba(255, 255, 255, 130));
            let mut ry = area.top() + 54.0;
            for (i, (label, cat, px, py)) in points.iter().take(6).enumerate() {
                if ry + 44.0 > area.bottom() - 42.0 { break; }
                let row = Rect::from_min_size(pos2(sx, ry), vec2(sw, 42.0));
                p.rect_filled(row, 8.0, rgba(255, 255, 255, 11));
                draw_pin(&p, Rect::from_center_size(pos2(row.left() + 20.0, row.center().y), vec2(16.0, 16.0)), pin_colors[i % 4], true);
                p.text(pos2(row.left() + 38.0, row.top() + 7.0), Align2::LEFT_TOP, label, fid(12.4, FONT_BOLD), WHITE);
                p.text(pos2(row.left() + 38.0, row.top() + 23.0), Align2::LEFT_TOP, format!("{} · {:.0}%, {:.0}%", cat, px * 100.0, py * 100.0), fid(10.6, FONT_SEMI), rgba(255, 255, 255, 125));
                ry += 48.0;
            }
            let btn = Rect::from_min_size(pos2(area.right() - 190.0, area.bottom() - 34.0), vec2(190.0, 34.0));
            if ctx_button(ui, &p, btn, crox_core::i18n::tr(lang, "Abrir mapa interactivo", "Open interactive map"), true) {
                app.selected_map_game = game.id.clone();
                app.navigate(Route::Maps);
            }
        }
        GameTab::Clips => {
            let list: Vec<crox_core::model::ClipEntry> = app.state.clips.iter().filter(|c| c.game_title == game.title).cloned().collect();
            p.text(pos2(area.left(), area.top() + 2.0), Align2::LEFT_TOP, format!("{} · {}", crox_core::i18n::tr(lang, "Momentos guardados", "Saved highlights"), list.len()), fid(14.0, FONT_BOLD), WHITE);
            let mut y = area.top() + 34.0;
            if list.is_empty() {
                let card = Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), 86.0));
                p.rect_filled(card, 10.0, rgba(255, 255, 255, 9));
                p.rect_stroke(card, 10.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 15)), StrokeKind::Inside);
                p.text(pos2(card.left() + 18.0, card.top() + 18.0), Align2::LEFT_TOP, crox_core::i18n::tr(lang, "Aún no hay momentos guardados para este juego.", "No highlights saved for this game yet."), fid(13.5, FONT_BOLD), WHITE);
                p.text(pos2(card.left() + 18.0, card.top() + 44.0), Align2::LEFT_TOP, crox_core::i18n::tr(lang, "Activa un mod Tier A o registra un highlight para crear el primero.", "Enable a Tier A mod or register a highlight to create your first one."), fid(11.8, FONT_SEMI), rgba(255, 255, 255, 140));
                y += 102.0;
            }
            let colors = [Color32::from_rgb(236, 255, 24), Color32::from_rgb(58, 214, 218), Color32::from_rgb(180, 150, 255)];
            for (i, clip) in list.iter().take(5).enumerate() {
                if y + 58.0 > area.bottom() - 44.0 { break; }
                let row = Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), 58.0));
                p.rect_filled(row, 10.0, rgba(255, 255, 255, 11));
                p.rect_stroke(row, 10.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 16)), StrokeKind::Inside);
                let badge_fill = colors[i % colors.len()];
                let b = Rect::from_min_size(pos2(row.left() + 14.0, row.top() + 16.0), vec2(56.0, 26.0));
                p.rect_filled(b, 7.0, rgba(20, 23, 28, 210));
                p.text(b.center(), Align2::CENTER_CENTER, format!("TIER {}", clip.tier), fid(9.2, FONT_EXTRA), badge_fill);
                p.text(pos2(row.left() + 84.0, row.top() + 10.0), Align2::LEFT_TOP, &clip.event_label, fid(13.2, FONT_BOLD), WHITE);
                let meta = format!("{} · {}s · {}", clip.created_at, clip.duration_secs, clip.active_mods.join(", "));
                p.text(pos2(row.left() + 84.0, row.top() + 32.0), Align2::LEFT_TOP, meta, fid(11.0, FONT_SEMI), rgba(255, 255, 255, 130));
                y += 65.0;
            }
            let b1 = Rect::from_min_size(pos2(area.right() - 168.0, area.bottom() - 34.0), vec2(168.0, 34.0));
            if ctx_button(ui, &p, b1, crox_core::i18n::tr(lang, "Registrar highlight", "Register highlight"), true) {
                app.navigate(Route::Clips);
            }
            let b2 = Rect::from_min_size(pos2(area.right() - 168.0 - 10.0 - 186.0, area.bottom() - 34.0), vec2(186.0, 34.0));
            if ctx_button(ui, &p, b2, crox_core::i18n::tr(lang, "Abrir Mejores momentos", "Open Best moments"), false) {
                app.navigate(Route::Clips);
            }
        }
        GameTab::Tools => {
            let cards = [
                (crox_core::i18n::tr(lang, "1 · Perfiles y mods sin buscar", "1 · Profiles and mods, sorted"), crox_core::i18n::tr(lang, "Activa o desactiva mods con un clic o con sus atajos F1–F9. Los cambios se guardan en tu perfil local al instante.", "Toggle mods with one click or their F1–F9 shortcuts. Changes are saved to your local profile instantly.")),
                (crox_core::i18n::tr(lang, "2 · Mapas y marcas", "2 · Maps and markers"), crox_core::i18n::tr(lang, "Guarda puntos de interés del juego y cambia entre tus mapas interactivos desde la barra lateral.", "Save points of interest for the game and switch between your interactive maps from the sidebar.")),
                (crox_core::i18n::tr(lang, "3 · Mejores momentos", "3 · Best moments"), crox_core::i18n::tr(lang, "Los mods Tier A crean clips automáticos. Regístralos o explóralos cuando quieras desde Mejores momentos.", "Tier A mods create automatic clips. Register or explore them anytime from Best moments.")),
                (crox_core::i18n::tr(lang, "4 · Ajusta Crox a tu manera", "4 · Make Crox yours"), crox_core::i18n::tr(lang, "Elige tema, sonido, efectos, accesibilidad y notificaciones desde Configuración.", "Choose theme, sound, effects, accessibility and notifications from Settings.")),
            ];
            let card_w = (area.width() - 14.0) * 0.5;
            let card_h = ((area.height() - 70.0 - 14.0) * 0.5).clamp(86.0, 160.0);
            for (i, (head, desc)) in cards.iter().enumerate() {
                let col = i % 2;
                let row = i / 2;
                let card = Rect::from_min_size(pos2(area.left() + col as f32 * (card_w + 14.0), area.top() + row as f32 * (card_h + 14.0)), vec2(card_w, card_h));
                p.rect_filled(card, 12.0, rgba(255, 255, 255, 10));
                p.rect_stroke(card, 12.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 16)), StrokeKind::Inside);
                p.text(pos2(card.left() + 16.0, card.top() + 13.0), Align2::LEFT_TOP, *head, fid(13.8, FONT_BOLD), WHITE);
                let galley = p.layout((*desc).to_string(), fid(11.6, FONT_SEMI), rgba(255, 255, 255, 148), card.width() - 32.0);
                p.galley(pos2(card.left() + 16.0, card.top() + 38.0), galley, WHITE);
                let (label, primary) = match i {
                    0 => (crox_core::i18n::tr(lang, "Personalizar mods", "Customize mods"), false),
                    1 => (crox_core::i18n::tr(lang, "Abrir mapa interactivo", "Open interactive map"), false),
                    2 => (crox_core::i18n::tr(lang, "Abrir Mejores momentos", "Open Best moments"), false),
                    _ => (crox_core::i18n::tr(lang, "Abrir Configuración", "Open Settings"), false),
                };
                let btn = Rect::from_min_size(pos2(card.left() + 16.0, card.bottom() - 40.0), vec2(card.width() - 32.0, 30.0));
                if ctx_button(ui, &p, btn, label, primary) {
                    match i {
                        0 => app.game_tab = GameTab::Customize,
                        1 => { app.selected_map_game = game.id.clone(); app.navigate(Route::Maps); }
                        2 => app.navigate(Route::Clips),
                        _ => app.show_settings_overlay = true,
                    }
                }
            }
            let total_h = card_h * 2.0 + 14.0;
            let by = (area.top() + total_h + 14.0).min(area.bottom() - 32.0);
            let pro = Rect::from_min_size(pos2(area.left(), by), vec2(168.0, 32.0));
            if ctx_button(ui, &p, pro, crox_core::i18n::tr(lang, "Conocer Crox Pro", "Discover Crox Pro"), true) {
                app.show_pro_modal = true;
            }
            let arch = Rect::from_min_size(pos2(area.left() + 180.0, by), vec2(186.0, 32.0));
            if ctx_button(ui, &p, arch, crox_core::i18n::tr(lang, "Ver arquitectura técnica", "View technical architecture"), false) {
                app.navigate(Route::Architecture);
            }
        }
        GameTab::Sessions => {
            let is_active = app.active_session.as_ref().map(|s| s.game_id == game.id).unwrap_or(false);
            let list: Vec<crox_core::model::SessionRecord> = app.state.sessions.iter().filter(|s| s.game_id == game.id).rev().cloned().collect();
            p.text(pos2(area.left(), area.top() + 2.0), Align2::LEFT_TOP, format!("{} · {}", crox_core::i18n::tr(lang, "Historial de sesiones", "Session history"), list.len()), fid(14.0, FONT_BOLD), WHITE);
            let mut y = area.top() + 34.0;
            if list.is_empty() {
                let card = Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), 86.0));
                p.rect_filled(card, 10.0, rgba(255, 255, 255, 9));
                p.rect_stroke(card, 10.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 15)), StrokeKind::Inside);
                p.text(pos2(card.left() + 18.0, card.top() + 18.0), Align2::LEFT_TOP, crox_core::i18n::tr(lang, "Todavía no hay sesiones registradas para este juego.", "No sessions recorded for this game yet."), fid(13.5, FONT_BOLD), WHITE);
                p.text(pos2(card.left() + 18.0, card.top() + 44.0), Align2::LEFT_TOP, crox_core::i18n::tr(lang, "Pulsa Iniciar sesión para llevar un seguimiento local de tu partida.", "Press Start session to keep a local track of your play time."), fid(11.8, FONT_SEMI), rgba(255, 255, 255, 140));
            }
            for session in list.iter().take(6) {
                if y + 48.0 > area.bottom() - 44.0 { break; }
                let row = Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), 44.0));
                p.rect_filled(row, 8.0, rgba(255, 255, 255, 11));
                p.text(pos2(row.left() + 16.0, row.center().y), Align2::LEFT_CENTER, &session.started_at, fid(12.4, FONT_BOLD), WHITE);
                p.text(pos2(row.right() - 16.0, row.center().y), Align2::RIGHT_CENTER, format!("{} min {} s · {} mods", session.duration_secs / 60, session.duration_secs % 60, session.mods_used), fid(11.8, FONT_SEMI), rgba(255, 255, 255, 160));
                y += 50.0;
            }
            let btn = Rect::from_min_size(pos2(area.right() - 168.0, area.bottom() - 34.0), vec2(168.0, 34.0));
            let label = if is_active { crox_core::i18n::tr(lang, "Detener sesión", "Stop session") } else { crox_core::i18n::tr(lang, "Iniciar sesión", "Start session") };
            if ctx_button(ui, &p, btn, label, true) {
                if is_active { app.stop_session(); } else { app.start_session(&game.id); }
            }
        }
        GameTab::Customize => {}
    }
}

fn render_play_menu(app: &mut CroxApp, ui: &mut Ui, game: &crox_core::model::Game, game_id: &str, play_rect: Rect, menu_open: bool, is_session: bool, menu_id: egui::Id) {
    if !menu_open { return; }
    let ctx = ui.ctx().clone();
    let lang = app.lang();
    let mut close_menu = false;
    egui::Area::new(egui::Id::new("crox_game_play_menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(play_rect.left(), play_rect.bottom() + 6.0))
        .show(&ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(45, 48, 56))
                .stroke(Stroke::new(1.0_f32, rgba(255, 255, 255, 26)))
                .corner_radius(10.0)
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.set_min_width(214.0);
                    if ui.button(crox_core::i18n::tr(lang, "Iniciar sesión de juego", "Start game session")).clicked() {
                        close_menu = true;
                        if !is_session { app.start_session(game_id); }
                    }
                    if ui.button(crox_core::i18n::tr(lang, "Detener sesión", "Stop session")).clicked() {
                        close_menu = true;
                        if is_session { app.stop_session(); }
                    }
                    if ui.button(crox_core::i18n::tr(lang, "Abrir carpeta del juego", "Open game folder")).clicked() {
                        close_menu = true;
                        if let Some(dir) = &game.install_dir {
                            let _ = std::process::Command::new("explorer").arg(dir).spawn();
                        }
                    }
                });
        });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { close_menu = true; }
    if close_menu { ui.memory_mut(|m| m.data.insert_temp(menu_id, false)); }
}

/// Compact, human-readable label for numeric mods. Real trainer scales use small
/// fractional steps (0.1x, 0.01x); large counters are abbreviated so they fit the pill.
fn numeric_label(value: f32, step: f32, unit: &str) -> String {
    if unit == "x" {
        return format!("{:.2}{}", value, unit);
    }
    if value.abs() >= 1_000_000.0 {
        return if value.abs() >= 1_000_000_000.0 {
            format!("{:.1}B", value / 1_000_000_000.0)
        } else {
            format!("{:.1}M", value / 1_000_000.0)
        };
    }
    let decimals = if step >= 1.0 { 0 } else if step >= 0.1 { 1 } else { 2 };
    format!("{:.*}{}", decimals as usize, value, unit)
}

fn apply_compact_actions(
    app: &mut CroxApp,
    game_id: &str,
    lang: crox_core::model::Language,
    actions: Vec<ModAction>,
) {
    for action in actions {
        match action {
            ModAction::Toggle(mid, enabled) => {
                // Motor real: solo se marca ON si se escribió y verificó la memoria del juego.
                app.set_mod_toggle(game_id, &mid, enabled);
            }
            ModAction::Numeric(mid, val) => {
                let mut name = String::new();
                if let Some(g) = app.state.find_game_mut(game_id) {
                    if let Some(m) = g.mods.iter_mut().find(|m| m.id == mid) {
                        let old = match &m.kind { ModKind::Numeric { value, .. } => *value, _ => val };
                        if let ModKind::Numeric { value, .. } = &mut m.kind { *value = val; }
                        name = if lang == crox_core::model::Language::Es { m.name_es.clone() } else { m.name_en.clone() };
                        app.cue(if val > old { AudioCue::Increase } else { AudioCue::Decrease });
                    }
                }
                app.mark_dirty();
                app.notify(format!("{}: {:.2}", name, val), false);
            }
            ModAction::ActionRun(mid) => {
                let mut name = String::new();
                let mut count = 0u32;
                let mut tier = 'B';
                if let Some(g) = app.state.find_game_mut(game_id) {
                    if let Some(m) = g.mods.iter_mut().find(|m| m.id == mid) {
                        if let ModKind::Action { last_triggered, count: c } = &mut m.kind {
                            *c += 1;
                            count = *c;
                            *last_triggered = Some(chrono::Local::now().format("%H:%M:%S").to_string());
                        }
                        name = if lang == crox_core::model::Language::Es { m.name_es.clone() } else { m.name_en.clone() };
                        tier = m.tier;
                    }
                }
                app.mark_dirty();
                app.cue(AudioCue::Execute);
                app.notify(format!("{} (#{})", name, count), false);
                if tier == 'A' && app.state.settings.auto_highlights_enabled {
                    let title = app.state.find_game(game_id).map(|g| g.title.clone()).unwrap_or_default();
                    app.trigger_clip_event(&title, &format!("{} — {}", title, name), 'A', vec![name]);
                }
            }
            ModAction::Capture(mid) => {
                app.capturing_hotkey = Some((game_id.to_string(), mid));
                app.notify(crox_core::i18n::tr(lang, "Pulsa una tecla para el atajo (Esc cancela).", "Press a key for the shortcut (Esc cancels)."), false);
            }
            ModAction::Info(mid) => {
                app.mod_info_id = Some(mid);
            }
            ModAction::Pin(_) | ModAction::Delete(_) => {}
        }
    }
}

/// Single-column, touch-sized layout for narrow windows (phones, split-screen, compact desktop).
fn render_compact(
    app: &mut CroxApp,
    ui: &mut Ui,
    game: &crox_core::model::Game,
    game_id: &str,
    is_session: bool,
    _total_mods: usize,
    accent: Color32,
) {
    let _ctx = ui.ctx().clone();
    let lang = app.lang();
    let full_w = ui.available_width().max(240.0);
    let painter = ui.painter().clone();
    let (header_rect, _) = ui.allocate_exact_size(vec2(full_w, 104.0), Sense::hover());
    let hx = header_rect.left();
    let hy = header_rect.top();
    let cover = Rect::from_min_size(pos2(hx, hy + 6.0), vec2(48.0, 68.0));
    painter.rect_filled(cover, 9.0, rgba(30, 34, 42, 235));
    if let Some(tid) = game.steam_app_id.and_then(|a| app.art.cover(a)) {
        egui::Image::new(egui::load::SizedTexture::new(tid, cover.size()))
            .fit_to_exact_size(cover.size())
            .corner_radius(9)
            .paint_at(ui, cover);
    } else if let Some(tid) = game.steam_app_id.and_then(|a| app.art.icon(a).or_else(|| app.art.row(a))).or_else(|| app.art.row(0)) {
        let sq = Rect::from_center_size(cover.center(), vec2(48.0, 48.0));
        egui::Image::new(egui::load::SizedTexture::new(tid, sq.size()))
            .fit_to_exact_size(sq.size())
            .corner_radius(9)
            .paint_at(ui, sq);
    }
    let title_galley = truncated_galley(&painter, &game.title, fid(20.0, FONT_EXTRA), WHITE, full_w - 68.0);
    painter.galley(pos2(hx + 60.0, hy + 8.0), title_galley, WHITE);

    let cy = hy + 66.0;
    let play_w = if full_w >= 368.0 { 124.0 } else { 106.0 };
    let play_rect = Rect::from_min_size(pos2(hx + 60.0, cy - 17.0), vec2(play_w, 34.0));
    let split_x = play_rect.left() + play_w - 38.0;
    let play_resp = ui.interact(Rect::from_min_max(play_rect.min, pos2(split_x, play_rect.bottom())), ui.id().with("gd_c_play"), Sense::click());
    let drop_rect = Rect::from_min_max(pos2(split_x, play_rect.top()), play_rect.max);
    let drop_resp = ui.interact(drop_rect, ui.id().with("gd_c_drop"), Sense::click());
    let btn_fill = if play_resp.hovered() || drop_resp.hovered() { Color32::from_rgb(231, 234, 239) } else { WHITE };
    painter.rect_filled(play_rect, 10.0, btn_fill);
    painter.line_segment([pos2(split_x, play_rect.top() + 8.0), pos2(split_x, play_rect.bottom() - 8.0)], Stroke::new(1.0_f32, rgba(20, 23, 28, 50)));
    let label = if is_session { crox_core::i18n::tr(lang, "Detener", "Stop") } else { crox_core::i18n::tr(lang, "Jugar", "Play") };
    draw_play(&painter, pos2(play_rect.left() + 17.0, cy), INK, 9.5);
    painter.text(pos2(play_rect.left() + 32.0, cy), Align2::LEFT_CENTER, label, fid(13.4, FONT_BOLD), INK);
    draw_chevron(&painter, pos2(split_x + 16.0, cy), true, INK, 4.0);

    let right = hx + full_w;
    let saved_rect = Rect::from_min_size(pos2(right - 112.0, cy - 16.0), vec2(112.0, 32.0));
    let saved_resp = ui.interact(saved_rect, ui.id().with("gd_c_saved"), Sense::click());
    painter.rect_filled(saved_rect, 16.0, if saved_resp.hovered() { rgba(60, 64, 73, 170) } else { rgba(21, 24, 30, 140) });
    painter.rect_stroke(saved_rect, 16.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 22)), StrokeKind::Inside);
    let sw_r = Rect::from_center_size(pos2(saved_rect.left() + 18.0, cy), vec2(26.0, 15.0));
    let save_on = app.state.settings.save_mods_enabled;
    painter.rect_filled(sw_r, 8.0, if save_on { CYAN } else { rgba(255, 255, 255, 40) });
    painter.circle_filled(pos2(if save_on { sw_r.right() - 7.5 } else { sw_r.left() + 7.5 }, cy), 5.5, WHITE);
    painter.text(pos2(saved_rect.left() + 34.0, cy), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "Guardar", "Save"), fid(9.6, FONT_BOLD), WHITE);
    let pro_badge = Rect::from_min_size(pos2(saved_rect.right() - 30.0, cy - 7.0), vec2(25.0, 14.0));
    let pro_a = Color32::from_rgb(78, 205, 232);
    let pro_b = Color32::from_rgb(196, 98, 226);
    mesh_rect(&painter, pro_badge, pro_a, pro_a, pro_b, pro_b);
    painter.text(pro_badge.center(), Align2::CENTER_CENTER, "PRO", fid(7.4, FONT_EXTRA), WHITE);
    if saved_resp.clicked() {
        app.state.settings.save_mods_enabled = !app.state.settings.save_mods_enabled;
        app.mark_dirty();
    }
    if full_w >= 368.0 {
        let bell_c = pos2(saved_rect.left() - 22.0, cy);
        let star_c = pos2(saved_rect.left() - 56.0, cy);
        let star_rect = Rect::from_center_size(star_c, vec2(32.0, 32.0));
        let bell_rect = Rect::from_center_size(bell_c, vec2(32.0, 32.0));
        let star_resp = ui.interact(star_rect, ui.id().with("gd_c_star"), Sense::click());
        let bell_resp = ui.interact(bell_rect, ui.id().with("gd_c_bell"), Sense::click());
        for (r, hov) in [(star_rect, star_resp.hovered()), (bell_rect, bell_resp.hovered())] {
            painter.rect_filled(r, 16.0, if hov { rgba(70, 73, 82, 180) } else { rgba(21, 24, 30, 140) });
            painter.rect_stroke(r, 16.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 22)), StrokeKind::Inside);
        }
        draw_star(&painter, star_c, 6.8, if game.favorite { YELLOW } else { WHITE }, game.favorite);
        draw_bell(&painter, bell_c, WHITE);
        if star_resp.clicked() {
            if let Some(g) = app.state.find_game_mut(game_id) { g.favorite = !g.favorite; }
            app.mark_dirty();
        }
        if bell_resp.clicked() {
            if let Some(g) = app.state.find_game_mut(game_id) { g.followed = !g.followed; }
            app.mark_dirty();
        }
    }
    if play_resp.clicked() {
        if is_session { app.stop_session(); } else { app.start_session(game_id); }
    }
    let menu_id = ui.id().with("gd_c_play_menu");
    let mut menu_open = ui.memory(|m| m.data.get_temp::<bool>(menu_id).unwrap_or(false));
    if drop_resp.clicked() {
        menu_open = !menu_open;
        ui.memory_mut(|m| m.data.insert_temp(menu_id, menu_open));
    }

    ui.add_space(8.0);
    if app.game_tab != GameTab::Customize {
        let panel_h = (ui.available_height() - 4.0).clamp(300.0, 640.0);
        let (panel_rect, _) = ui.allocate_exact_size(vec2(full_w, panel_h), Sense::hover());
        render_context_tab(app, &mut *ui, game, panel_rect);
        render_play_menu(app, &mut *ui, game, game_id, play_rect, menu_open, is_session, menu_id);
        return;
    }

    // Toolbar: chips, search and add stay on a single row.
    let (tb_rect, _) = ui.allocate_exact_size(vec2(full_w, 32.0), Sense::hover());
    let chip_rect = Rect::from_min_size(tb_rect.min, vec2(74.0, 32.0));
    let chip_resp = ui.interact(chip_rect, ui.id().with("gd_c_chip"), Sense::click());
    painter.rect_filled(chip_rect, 16.0, if chip_resp.hovered() { Color32::from_rgb(228, 232, 238) } else { WHITE });
    draw_grid_icon(&painter, Rect::from_center_size(pos2(chip_rect.left() + 18.0, chip_rect.center().y), vec2(14.0, 14.0)), INK);
    painter.text(pos2(chip_rect.left() + 31.0, chip_rect.center().y), Align2::LEFT_CENTER, "Todos", fid(11.8, FONT_BOLD), INK);
    if chip_resp.clicked() {
        app.selected_category = None;
        app.pinned_only = false;
        app.game_mod_search.clear();
    }
    let add_w = 58.0;
    let filter_d = 30.0;
    let gap = 5.0;
    let search_left = chip_rect.right() + gap;
    let search_w = (full_w - 74.0 - gap - filter_d - gap - add_w).max(70.0);
    let search_rect = Rect::from_min_size(pos2(search_left, tb_rect.top()), vec2(search_w, 32.0));
    let filter_rect = Rect::from_center_size(pos2(search_rect.right() + gap + filter_d * 0.5, tb_rect.center().y), vec2(filter_d, filter_d));
    let add_rect = Rect::from_min_size(pos2(filter_rect.right() + gap, tb_rect.top()), vec2(add_w, 32.0));
    let filter_resp = ui.interact(filter_rect, ui.id().with("gd_c_filter"), Sense::click());
    let add_resp = ui.interact(add_rect, ui.id().with("gd_c_add_mod"), Sense::click());
    painter.rect_filled(search_rect, 10.0, rgba(255, 255, 255, 26));
    painter.rect_stroke(search_rect, 10.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 28)), StrokeKind::Inside);
    draw_magnifier(&painter, pos2(search_rect.left() + 16.0, search_rect.center().y), rgba(255, 255, 255, 215));
    painter.rect_filled(filter_rect, 15.0, if app.pinned_only { CYAN } else if filter_resp.hovered() { rgba(100, 104, 114, 200) } else { rgba(255, 255, 255, 26) });
    draw_filter_icon(&painter, filter_rect, if app.pinned_only { INK } else { WHITE });
    if filter_resp.clicked() { app.pinned_only = !app.pinned_only; }
    painter.rect_filled(add_rect, 9.0, if add_resp.hovered() { Color32::from_rgb(246, 255, 96) } else { YELLOW });
    painter.text(add_rect.center(), Align2::CENTER_CENTER, "+ Mod", fid(11.4, FONT_BOLD), INK);
    if add_resp.clicked() { app.show_add_mod_modal = true; }
    let hint = crox_core::i18n::tr(lang, "Buscar mods", "Search mods");
    let edit_rect = Rect::from_min_max(pos2(search_rect.left() + 31.0, search_rect.top() + 2.0), pos2(search_rect.right() - 6.0, search_rect.bottom() - 2.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(edit_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add(
        egui::TextEdit::singleline(&mut app.game_mod_search)
            .id(ui.id().with("gd_mod_search_edit_compact"))
            .frame(false)
            .desired_width(edit_rect.width())
            .margin(egui::Margin::symmetric(0, 5))
            .hint_text(egui::RichText::new(hint).size(12.6).color(rgba(255, 255, 255, 190)))
            .font(fid(12.6, FONT_SEMI))
            .text_color(WHITE),
    );
    ui.add_space(10.0);

    let query = app.game_mod_search.trim().to_lowercase();
    let mut groups: Vec<(ModCategory, Vec<ModEntry>)> = Vec::new();
    for cat in ModCategory::ALL {
        let items: Vec<ModEntry> = game.mods.iter().filter(|m| {
            m.category == cat
                && (!app.pinned_only || m.pinned)
                && (query.is_empty()
                    || m.name_es.to_lowercase().contains(&query)
                    || m.name_en.to_lowercase().contains(&query)
                    || m.description_es.to_lowercase().contains(&query)
                    || m.description_en.to_lowercase().contains(&query))
        }).cloned().collect();
        if !items.is_empty() { groups.push((cat, items)); }
    }
    let collapsed_key = ui.id().with("gd_collapsed_groups");
    let mut collapsed: HashSet<String> = ui.memory(|m| m.data.get_temp(collapsed_key).unwrap_or_default());
    let mut panel_h = 12.0_f32;
    for (cat, items) in &groups {
        panel_h += 36.0;
        if !collapsed.contains(&format!("{:?}", cat)) { panel_h += items.len() as f32 * 38.0; }
        panel_h += 4.0;
    }
    if groups.is_empty() { panel_h = 116.0; }
    let (panel_rect, _) = ui.allocate_exact_size(vec2(full_w, panel_h), Sense::hover());
    let le = ui.new_child(UiBuilder::new().max_rect(panel_rect).layout(egui::Layout::top_down(egui::Align::Min)));
    let lp = le.painter().clone();
    lp.rect_filled(panel_rect, 14.0, rgba(17, 20, 25, 206));
    lp.rect_stroke(panel_rect, 14.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 16)), StrokeKind::Inside);
    if groups.is_empty() {
        lp.text(pos2(panel_rect.center().x, panel_rect.top() + 56.0), Align2::CENTER_CENTER, crox_core::i18n::tr(lang, "No hay mods que coincidan con este filtro.", "No mods match this filter."), fid(12.8, FONT_SEMI), rgba(255, 255, 255, 170));
    }
    let mut actions: Vec<ModAction> = Vec::new();
    let active_capture = app.capturing_hotkey.clone();
    let mut y = panel_rect.top() + 6.0;
    for (cat, items) in &groups {
        let cat_key = format!("{:?}", cat);
        let is_collapsed = collapsed.contains(&cat_key);
        let header_rect = Rect::from_min_size(pos2(panel_rect.left(), y), vec2(full_w, 36.0));
        let h_resp = le.interact(header_rect, le.id().with(("gd_c_group", cat_key.clone())), Sense::click());
        if h_resp.hovered() {
            lp.rect_filled(Rect::from_min_size(header_rect.min + vec2(4.0, 1.0), vec2(full_w - 8.0, 34.0)), 8.0, rgba(255, 255, 255, 10));
        }
        draw_cat_icon(&lp, pos2(panel_rect.left() + 20.0, header_rect.center().y), *cat, WHITE);
        let cat_label = cat.label(lang);
        lp.text(pos2(panel_rect.left() + 38.0, header_rect.center().y), Align2::LEFT_CENTER, cat_label, fid(13.2, FONT_BOLD), WHITE);
        let cw = lp.layout_no_wrap(cat_label.to_string(), fid(13.2, FONT_BOLD), WHITE).size().x;
        lp.text(pos2(panel_rect.left() + 44.0 + cw, header_rect.center().y + 1.0), Align2::LEFT_CENTER, format!("{}", items.len()), fid(10.4, FONT_SEMI), rgba(255, 255, 255, 105));
        draw_chevron(&lp, pos2(header_rect.right() - 18.0, header_rect.center().y), !is_collapsed, rgba(255, 255, 255, 160), 4.0);
        if h_resp.clicked() {
            if is_collapsed { collapsed.remove(&cat_key); } else { collapsed.insert(cat_key.clone()); }
        }
        y += 36.0;
        if !is_collapsed {
            for m in items {
                let row_rect = Rect::from_min_size(pos2(panel_rect.left(), y), vec2(full_w, 38.0));
                let row_resp = le.interact(row_rect, le.id().with(("gd_c_row", m.id.clone())), Sense::hover());
                if row_resp.hovered() {
                    lp.rect_filled(Rect::from_min_size(row_rect.min + vec2(2.0, 0.0), vec2(full_w - 4.0, 37.0)), 8.0, rgba(255, 255, 255, 11));
                    lp.rect_filled(Rect::from_min_size(row_rect.min + vec2(2.0, 0.0), vec2(2.0, 37.0)), 1.0, rgba(accent.r(), accent.g(), accent.b(), 180));
                }
                let cy = row_rect.center().y;
                draw_bolt(&lp, pos2(row_rect.left() + 16.0, cy), rgba(255, 255, 255, 155));
                let right = row_rect.right();
                let hotkey_rect = Rect::from_min_size(pos2(right - 60.0, cy - 13.0), vec2(44.0, 26.0));
                let hk_resp = le.interact(hotkey_rect, le.id().with(("gd_c_hk", m.id.clone())), Sense::click());
                let is_capturing = active_capture.as_ref().map(|(gid, mid)| gid == game_id && mid == &m.id).unwrap_or(false);
                lp.rect_filled(hotkey_rect, 7.0, if is_capturing { rgba(30, 66, 72, 235) } else if hk_resp.hovered() { rgba(70, 74, 84, 215) } else { rgba(42, 46, 55, 205) });
                lp.rect_stroke(hotkey_rect, 7.0, Stroke::new(1.0_f32, if is_capturing { CYAN } else { rgba(255, 255, 255, 18) }), StrokeKind::Inside);
                let hk_txt = if is_capturing { "…".to_string() } else { m.hotkey.clone() };
                let hk_galley = truncated_galley(&lp, &hk_txt, fid(10.0, FONT_BOLD), WHITE, 38.0);
                lp.galley(pos2(hotkey_rect.center().x - hk_galley.size().x * 0.5, hotkey_rect.center().y - hk_galley.size().y * 0.5), hk_galley, WHITE);
                if hk_resp.clicked() { actions.push(ModAction::Capture(m.id.clone())); }

                let seg_x = hotkey_rect.left() - 6.0 - 100.0;
                let name = if lang == crox_core::model::Language::Es { &m.name_es } else { &m.name_en };
                let name_max = (seg_x - (row_rect.left() + 30.0) - 6.0).max(40.0);
                let name_galley = truncated_galley(&lp, name, fid(12.4, FONT_BOLD), WHITE, name_max);
                let nw = name_galley.size().x;
                lp.galley(pos2(row_rect.left() + 30.0, cy - name_galley.size().y * 0.5 - 0.5), name_galley, WHITE);
                if m.tier == 'A' && row_rect.left() + 30.0 + nw + 16.0 < seg_x {
                    let info_c = pos2(row_rect.left() + 30.0 + nw + 9.0, cy);
                    let info_rect = Rect::from_center_size(info_c, vec2(20.0, 20.0));
                    let info_resp = le.interact(info_rect, le.id().with(("gd_c_info", m.id.clone())), Sense::click());
                    draw_info(&lp, info_c, if info_resp.hovered() { rgba(255, 255, 130, 255) } else { YELLOW });
                    let info_resp = info_resp.on_hover_text(crox_core::i18n::tr(lang, "Qué hace y cómo está configurado (clic para ver)", "What it does and how it is configured (click to view)"));
                    if info_resp.clicked() { actions.push(ModAction::Info(m.id.clone())); }
                }
                match &m.kind {
                    ModKind::Toggle { enabled } => {
                        let tr = Rect::from_min_size(pos2(seg_x + 4.0, cy - 12.0), vec2(64.0, 24.0));
                        lp.rect_filled(tr, 7.0, rgba(8, 10, 14, 100));
                        let off_rect = Rect::from_min_max(tr.min, pos2(tr.center().x, tr.max.y));
                        let on_rect = Rect::from_min_max(pos2(tr.center().x, tr.min.y), tr.max);
                        let off_resp = le.interact(off_rect, le.id().with(("gd_c_off", m.id.clone())), Sense::click());
                        let on_resp = le.interact(on_rect, le.id().with(("gd_c_on", m.id.clone())), Sense::click());
                        if *enabled {
                            lp.rect_filled(on_rect, 6.5, CYAN);
                            lp.text(off_rect.center(), Align2::CENTER_CENTER, "OFF", fid(9.8, FONT_BOLD), rgba(255, 255, 255, 125));
                            lp.text(on_rect.center(), Align2::CENTER_CENTER, "ON", fid(9.8, FONT_BOLD), INK);
                        } else {
                            lp.rect_filled(off_rect, 6.5, if off_resp.hovered() { rgba(120, 124, 134, 230) } else { rgba(94, 98, 108, 220) });
                            lp.text(off_rect.center(), Align2::CENTER_CENTER, "OFF", fid(9.8, FONT_BOLD), WHITE);
                            lp.text(on_rect.center(), Align2::CENTER_CENTER, "ON", fid(9.8, FONT_BOLD), rgba(255, 255, 255, 135));
                        }
                        if off_resp.clicked() && *enabled { actions.push(ModAction::Toggle(m.id.clone(), false)); }
                        if on_resp.clicked() && !*enabled { actions.push(ModAction::Toggle(m.id.clone(), true)); }
                    }
                    ModKind::Numeric { value, min, max, step, unit } => {
                        let minus = Rect::from_center_size(pos2(seg_x + 8.0, cy), vec2(18.0, 24.0));
                        let val_rect = Rect::from_center_size(pos2(seg_x + 45.0, cy), vec2(38.0, 24.0));
                        let plus = Rect::from_center_size(pos2(seg_x + 82.0, cy), vec2(18.0, 24.0));
                        let m_resp = le.interact(minus, le.id().with(("gd_c_minus", m.id.clone())), Sense::click());
                        let p_resp = le.interact(plus, le.id().with(("gd_c_plus", m.id.clone())), Sense::click());
                        lp.rect_filled(minus, 6.0, if m_resp.hovered() { rgba(255, 255, 255, 38) } else { rgba(8, 10, 14, 100) });
                        lp.rect_filled(plus, 6.0, if p_resp.hovered() { rgba(255, 255, 255, 38) } else { rgba(8, 10, 14, 100) });
                        lp.text(minus.center(), Align2::CENTER_CENTER, "−", fid(11.0, FONT_BOLD), WHITE);
                        lp.text(plus.center(), Align2::CENTER_CENTER, "+", fid(11.0, FONT_BOLD), WHITE);
                        lp.rect_filled(val_rect, 6.0, rgba(8, 10, 14, 130));
                        let val_txt = numeric_label(*value, *step, unit);
                        lp.text(val_rect.center(), Align2::CENTER_CENTER, val_txt, fid(10.0, FONT_BOLD), WHITE);
                        if m_resp.clicked() { actions.push(ModAction::Numeric(m.id.clone(), (*value - *step).max(*min))); }
                        if p_resp.clicked() { actions.push(ModAction::Numeric(m.id.clone(), (*value + *step).min(*max))); }
                    }
                    ModKind::Action { count, .. } => {
                        let apply_rect = Rect::from_min_size(pos2(seg_x + 2.0, cy - 11.0), vec2(72.0, 22.0));
                        let a_resp = le.interact(apply_rect, le.id().with(("gd_c_apply", m.id.clone())), Sense::click());
                        lp.rect_filled(apply_rect, 6.0, if a_resp.hovered() { Color32::from_rgb(246, 255, 96) } else { YELLOW });
                        lp.text(apply_rect.center(), Align2::CENTER_CENTER, format!("Aplicar · {}", count), fid(8.8, FONT_BOLD), INK);
                        if a_resp.clicked() { actions.push(ModAction::ActionRun(m.id.clone())); }
                    }
                }
                y += 38.0;
            }
            y += 4.0;
        }
    }
    le.memory_mut(|m| m.data.insert_temp(collapsed_key, collapsed));
    apply_compact_actions(app, game_id, lang, actions);
    render_play_menu(app, &mut *ui, game, game_id, play_rect, menu_open, is_session, menu_id);
}


fn render_without_mods(app: &mut CroxApp, ui: &mut Ui, game: &crox_core::model::Game, game_id: &str, lang: crox_core::model::Language, accent: Color32) {
    use egui::CornerRadius;
    use crate::ui::col;
    let tr = crox_core::i18n::tr;
    egui::Frame::new().inner_margin(egui::Margin { left: 30, right: 30, top: 22, bottom: 22 }).show(ui, |ui| {
        let w = ui.available_width().min(640.0);
        let mut launch = false;
        let mut back = false;
        ui.allocate_ui_with_layout(vec2(w, 0.0), egui::Layout::top_down(egui::Align::Center), |ui| {
            ui.set_width(w);
            ui.add_space(18.0);
            let cw = w.min(440.0);
            let ch = cw * 215.0 / 460.0;
            let (r, _) = ui.allocate_exact_size(vec2(cw, ch), Sense::hover());
            if let Some(tid) = game.steam_app_id.and_then(|a| app.art.cover(a)) {
                egui::Image::new(egui::load::SizedTexture::new(tid, r.size())).fit_to_exact_size(r.size()).corner_radius(CornerRadius::same(16)).paint_at(ui, r);
            } else {
                ui.painter().rect_filled(r, 16.0, col(game.accent_rgb));
                ui.painter().text(r.center(), Align2::CENTER_CENTER, &game.title, fid(24.0, FONT_BOLD), Color32::WHITE);
            }
            ui.add_space(22.0);
            egui::Frame::new().fill(Color32::from_rgba_unmultiplied(22, 26, 34, 220)).stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(24))).corner_radius(CornerRadius::same(10)).inner_margin(egui::Margin::symmetric(14, 6)).show(ui, |ui| {
                ui.label(egui::RichText::new(tr(lang, "INICIAR SIN MODS", "LAUNCH WITHOUT MODS")).font(fid(11.0, FONT_BOLD)).color(Color32::from_rgb(210, 218, 232)));
            });
            ui.add_space(10.0);
            ui.label(egui::RichText::new(&game.title).font(fid(30.0, FONT_BOLD)).color(Color32::WHITE));
            ui.add_space(12.0);
            ui.add(egui::Label::new(egui::RichText::new(tr(lang, "Este juego no admite mods ni scripts por su composición (multijugador competitivo o servicio online). Crox puede iniciarlo tal como lo instala Steam, sin modificar ni inyectar nada.", "This game does not support mods or scripts because of its design (competitive multiplayer or online service). Crox can launch it exactly as installed by Steam, without modifying or injecting anything.")).font(fid(14.0, FONT_SEMI)).color(Color32::from_rgb(206, 213, 226))).wrap());
            ui.add_space(22.0);
            let btn = egui::Button::new(egui::RichText::new(tr(lang, "Iniciar sin mods", "Launch without mods")).font(fid(14.0, FONT_BOLD)).color(Color32::from_rgb(16, 20, 14))).fill(accent).corner_radius(CornerRadius::same(12)).min_size(vec2(240.0, 44.0));
            if ui.add(btn).clicked() { launch = true; }
            ui.add_space(10.0);
            if ui.add(egui::Button::new(egui::RichText::new(tr(lang, "Volver a Biblioteca", "Back to Library")).font(fid(12.5, FONT_SEMI)).color(Color32::from_rgb(198, 206, 220))).fill(Color32::from_white_alpha(10)).stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(24))).corner_radius(CornerRadius::same(10)).min_size(vec2(180.0, 34.0))).clicked() { back = true; }
        });
        if launch { app.launch_without_mods(game_id); }
        if back { app.navigate(crate::app::Route::Library); }
    });
}

/// Human-readable explanation for the yellow information badge. Uses the
/// trainer description when Wand supplied one; for RE Revelations 2 it documents
/// what the locally verified patch/hook actually changes and its caveats.
fn mod_help_text(m: &crox_core::model::ModEntry, lang: crox_core::model::Language) -> String {
    let es = lang == crox_core::model::Language::Es;
    let known = match m.id.as_str() {
        "jjd84fso" => Some(if es { "Mantiene la salud actual de los personajes en su valor máximo. Si un personaje ya está a 0 no se le revive; el parche se reaplica cada ~60 ms mientras el mod está ON." } else { "Keeps the current health of both players at max. A character already at 0 is never revived; the patch is re-applied every ~60 ms while ON." }),
        "9qtu0axl" => Some(if es { "Mantiene al menos 1 bala en el cargador al disparar (hook x86 en la escritura del cargador). No repone la munición de reserva." } else { "Keeps at least 1 round in the magazine when firing (x86 hook on the clip write). Does not refill reserve ammunition." }),
        "7ce0se0e" => Some(if es { "Objetos ilimitados: al consumir hierbas, torniquetes, desinfectante, subarmas o bolsas de munición compatibles, repone la cantidad del objeto para que no se agote (hook x86 en itemReadOnUse). Pruébalo usando un objeto en partida." } else { "Unlimited items: when using compatible herbs, tourniquets, disinfectant, sub-weapons or ammo pouches, restores the item quantity so it is not depleted (x86 hook on itemReadOnUse)." }),
        "l79xdb9y" => Some(if es { "Matar Rápido: fija en 100.000 el daño de los golpes a enemigos (nunca a los jugadores ni a daño no finito). Confirmado funcionando en partida." } else { "Fast Kill: sets melee/enemy damage to 100,000 (never applies to players or non-finite damage). Confirmed working in gameplay." }),
        "btiie89b" => Some(if es { "BP ilimitados: mantiene los BP de Raid en 9.999.999 (escritura verificada en memoria)." } else { "Unlimited BP: keeps Raid BP at 9,999,999 (verified memory write)." }),
        "9qhqe2ql" => Some(if es { "Oro ilimitado: mantiene el oro en 9.999.999 (entero de 64 bits verificado en memoria)." } else { "Unlimited Gold: keeps gold at 9,999,999 (verified 64-bit memory write)." }),
        "7huorm9n" => Some(if es { "Puntos de Habilidad ilimitados: mantiene los SP en 9.999.999 (congelación del dato de SP de la tabla pública; sin hook de código)." } else { "Unlimited Skill Points: keeps SP at 9,999,999 (data freeze of the public table SP field; no code hook)." }),
        "hrqefz6m" => Some(if es { "Mega XP: todavía no existe un perfil verificado para esta build. Crox lo bloquea y nunca lo marca como ON; hace falta una sesión Raid con EXP obtenida para validarlo." } else { "Mega XP: no verified profile for this build yet. Crox refuses to enable it until validated in a Raid session." }),
        _ => None,
    };
    if let Some(t) = known { return t.to_string(); }
    let d = if es { m.description_es.trim() } else { m.description_en.trim() };
    if !d.is_empty() { return d.to_string(); }
    if es { "Control del trainer de este juego. Crox solo lo aplica si existe un parche o hook verificado para tu versión; de lo contrario lo rechaza y permanece OFF.".to_string() } else { "Trainer control for this game. Crox only applies it when a verified patch or hook exists for your build; otherwise it refuses and stays OFF.".to_string() }
}

fn render_mod_info(app: &mut CroxApp, ctx: &egui::Context, ui_game_id: &str, lang: crox_core::model::Language) {
    let Some(mid) = app.mod_info_id.clone() else { return; };
    let Some(game) = app.state.find_game(ui_game_id).cloned() else { app.mod_info_id = None; return; };
    let Some(m) = game.mods.iter().find(|m| m.id == mid).cloned() else { app.mod_info_id = None; return; };
    let es = lang == crox_core::model::Language::Es;
    let tr = crox_core::i18n::tr;
    let appid = game.steam_app_id.unwrap_or(0);
    let supported = crox_process::NativeRuntime::mod_is_supported(appid, &m.id);
    let mut open = true;
    let mut close_clicked = false;
    egui::Window::new(tr(lang, "Información del mod", "Mod information"))
        .id(egui::Id::new("crox_mod_info_card"))
        .collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .open(&mut open)
        .frame(egui::Frame::new().fill(Color32::from_rgb(24, 27, 34)).stroke(Stroke::new(1.0_f32, Color32::from_rgb(66, 72, 84))).corner_radius(14.0).inner_margin(egui::Margin::same(20)))
        .show(ctx, |ui| {
            ui.set_max_width(470.0);
            let name = if es { &m.name_es } else { &m.name_en };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("i").font(fid(19.0, FONT_EXTRA)).color(YELLOW));
                ui.label(egui::RichText::new(name).font(fid(19.0, FONT_EXTRA)).color(WHITE));
            });
            ui.add_space(4.0);
            ui.label(egui::RichText::new(if es { "Qué hace" } else { "What it does" }).font(fid(11.0, FONT_BOLD)).color(YELLOW));
            ui.add(egui::Label::new(egui::RichText::new(mod_help_text(&m, lang)).font(fid(13.0, FONT_SEMI)).color(Color32::from_rgb(224, 228, 236))).wrap());
            ui.add_space(10.0);
            ui.label(egui::RichText::new(if es { "Configuración en Crox" } else { "Configuration in Crox" }).font(fid(11.0, FONT_BOLD)).color(YELLOW));
            let cfg = match &m.kind {
                ModKind::Toggle { enabled } => if *enabled { if es { "Tipo: interruptor · Estado: ON (aplicado y verificado)".to_string() } else { "Type: toggle · State: ON (applied and verified)".to_string() } } else if es { "Tipo: interruptor · Estado: OFF".to_string() } else { "Type: toggle · State: OFF".to_string() },
                ModKind::Numeric { value, min, max, step, unit } => format!("{}: {} · {} {}–{} · {} {}", if es { "Tipo: deslizador" } else { "Type: slider" }, numeric_label(*value, *step, unit), if es { "Rango" } else { "Range" }, numeric_label(*min, *step, unit), numeric_label(*max, *step, unit), if es { "Paso" } else { "Step" }, numeric_label(*step, *step, "")),
                ModKind::Action { count, .. } => format!("{} · {} {}", if es { "Tipo: acción repetible · Usos" } else { "Type: repeatable action · Uses" }, count, if es { "(sin efecto en memoria)" } else { "(no memory effect)" }),
            };
            let hk = if m.hotkey.trim().is_empty() || m.hotkey.trim() == "—" { if es { "Sin atajo asignado" } else { "No shortcut assigned" } } else { &m.hotkey };
            let engine = if supported { if es { "Parche/hook verificado para esta versión: Crox puede aplicarlo con el motor real." } else { "Verified patch/hook for this build: Crox can apply it with the real engine." } } else if es { "Sin parche verificado para esta versión: Crox lo rechaza honestamente y permanece OFF." } else { "No verified patch for this build: Crox refuses it and keeps it OFF." };
            for line in [cfg, format!("{}: {}", if es { "Atajo" } else { "Shortcut" }, hk), format!("{}: {}", if es { "Motor" } else { "Engine" }, engine)] {
                ui.add(egui::Label::new(egui::RichText::new(format!("• {line}")).font(fid(12.4, FONT_SEMI)).color(Color32::from_rgb(205, 212, 224))).wrap());
                ui.add_space(2.0);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(egui::RichText::new(tr(lang, "Cerrar", "Close")).color(Color32::WHITE)).fill(Color32::from_rgb(54, 60, 72)).corner_radius(8.0)).clicked() { close_clicked = true; }
                ui.label(egui::RichText::new(if es { "La información corresponde a los datos reales del trainer y al motor de Crox." } else { "Information reflects the real trainer data and Crox engine." }).font(fid(10.5, FONT_SEMI)).color(Color32::from_rgb(148, 156, 170)));
            });
        });
    if close_clicked || !open || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { app.mod_info_id = None; }
}

pub fn render(app: &mut CroxApp, ui: &mut Ui, game_id: &str) {
    let lang = app.lang();
    let Some(game) = app.state.find_game(game_id).cloned() else {
        ui.label(crox_core::i18n::tr(lang, "Juego no encontrado.", "Game not found."));
        return;
    };
    let ctx = ui.ctx().clone();
    render_mod_info(app, &ctx, game_id, lang);
    let is_session = app
        .active_session
        .as_ref()
        .map(|s| s.game_id == game.id)
        .unwrap_or(false);
    let total_mods = game.mods.len();
    let active_mods = game
        .mods
        .iter()
        .filter(|m| matches!(m.kind, ModKind::Toggle { enabled: true }))
        .count();
    let sessions_count = app.state.sessions.iter().filter(|s| s.game_id == game.id).count();
    let clips_count = app.state.clips.iter().filter(|c| c.game_title == game.title).count();
    let pins: Vec<(String, f32, f32)> = app
        .state
        .map_pins
        .iter()
        .filter(|p| p.game_id == game.id)
        .map(|p| (p.label.clone(), p.x, p.y))
        .collect();
    let accent = Color32::from_rgb(game.accent_rgb[0], game.accent_rgb[1], game.accent_rgb[2]);
    if total_mods == 0 {
        render_without_mods(app, ui, &game, game_id, lang, accent);
        return;
    }

    const LEFT_MARGIN: f32 = 20.0;
    const RIGHT_MARGIN: f32 = 14.0;
    const TOP_MARGIN: f32 = 14.0;
    const GAP: f32 = 14.0;
    let raw_avail = (ui.available_width() - LEFT_MARGIN - RIGHT_MARGIN).max(0.0);
    let compact_page = raw_avail < 760.0;
    let avail_w = raw_avail.max(640.0);
    let right_w = 408.0_f32.min((avail_w * 0.37).max(330.0));
    let left_w = (avail_w - right_w - GAP).max(360.0);

    egui::Frame::new()
        .fill(Color32::TRANSPARENT)
        .inner_margin(egui::Margin {
            left: LEFT_MARGIN as i8,
            right: RIGHT_MARGIN as i8,
            top: TOP_MARGIN as i8,
            bottom: 24,
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let full_w = ui.available_width();
            if compact_page {
                render_compact(app, &mut *ui, &game, game_id, is_session, total_mods, accent);
                return;
            }
            let painter = ui.painter().clone();

            // ───────────────────────── Header ─────────────────────────
            let (header_rect, _) = ui.allocate_exact_size(vec2(full_w, 122.0), Sense::hover());
            let hx = header_rect.left();
            let hy = header_rect.top();
            let cover = Rect::from_min_size(pos2(hx, hy + 16.0), vec2(56.0, 80.0));
            painter.rect_filled(cover, 10.0, rgba(30, 34, 42, 235));
            let portrait = game.steam_app_id.and_then(|a| app.art.cover(a));
            if let Some(tid) = portrait {
                egui::Image::new(egui::load::SizedTexture::new(tid, cover.size()))
                    .fit_to_exact_size(cover.size())
                    .corner_radius(10)
                    .paint_at(ui, cover);
            } else if let Some(tid) = game.steam_app_id.and_then(|a| app.art.icon(a).or_else(|| app.art.row(a))).or_else(|| app.art.row(0)) {
                // Without a portrait asset keep the square tile undistorted inside the 56×80 well.
                let sq = Rect::from_center_size(cover.center(), vec2(56.0, 56.0));
                egui::Image::new(egui::load::SizedTexture::new(tid, sq.size()))
                    .fit_to_exact_size(sq.size())
                    .corner_radius(10)
                    .paint_at(ui, sq);
            } else {
                painter.text(
                    cover.center(),
                    Align2::CENTER_CENTER,
                    game.title.chars().next().unwrap_or('C').to_string(),
                    fid(30.0, FONT_EXTRA),
                    accent,
                );
            }
            let title_galley = truncated_galley(&painter, &game.title, fid(24.0, FONT_EXTRA), WHITE, full_w - 460.0);
            painter.galley(pos2(hx + 68.0, hy + 14.0), title_galley, WHITE);

            let ctrl_y = hy + 76.0;
            let play_rect = Rect::from_min_size(pos2(hx + 68.0, ctrl_y - 19.0), vec2(168.0, 38.0));
            let split_x = play_rect.left() + 104.0;
            let play_resp = ui.interact(
                Rect::from_min_max(play_rect.min, pos2(split_x, play_rect.bottom())),
                ui.id().with("gd_play"),
                Sense::click(),
            );
            let drop_rect = Rect::from_min_max(pos2(split_x, play_rect.top()), play_rect.max);
            let drop_resp = ui.interact(drop_rect, ui.id().with("gd_play_drop"), Sense::click());
            let btn_fill = if play_resp.hovered() || drop_resp.hovered() {
                Color32::from_rgb(231, 234, 239)
            } else {
                WHITE
            };
            painter.rect_filled(play_rect, 10.0, btn_fill);
            painter.line_segment(
                [pos2(split_x, play_rect.top() + 9.0), pos2(split_x, play_rect.bottom() - 9.0)],
                Stroke::new(1.0_f32, rgba(20, 23, 28, 50)),
            );
            let play_label = if is_session {
                crox_core::i18n::tr(lang, "Detener", "Stop")
            } else {
                crox_core::i18n::tr(lang, "Jugar", "Play")
            };
            draw_play(&painter, pos2(play_rect.left() + 27.0, play_rect.center().y), INK, 11.0);
            painter.text(
                pos2(play_rect.left() + 44.0, play_rect.center().y),
                Align2::LEFT_CENTER,
                play_label,
                fid(14.0, FONT_BOLD),
                INK,
            );
            draw_chevron(&painter, pos2(split_x + 17.0, play_rect.center().y), true, INK, 4.0);

            let right = header_rect.right();
            let dots_c = pos2(right - 17.0, ctrl_y);
            let help_rect = Rect::from_min_size(pos2(dots_c.x - 17.0 - 8.0 - 82.0, ctrl_y - 18.0), vec2(82.0, 36.0));
            let pro_rect = Rect::from_min_size(pos2(help_rect.left() - 8.0 - 184.0, ctrl_y - 18.0), vec2(184.0, 36.0));
            let bell_c = pos2(pro_rect.left() - 27.0, ctrl_y);
            let star_c = pos2(bell_c.x - 40.0, ctrl_y);
            let star_rect = Rect::from_center_size(star_c, vec2(36.0, 36.0));
            let bell_rect = Rect::from_center_size(bell_c, vec2(36.0, 36.0));
            let dots_rect = Rect::from_center_size(dots_c, vec2(34.0, 36.0));
            let star_resp = ui.interact(star_rect, ui.id().with("gd_star"), Sense::click());
            let bell_resp = ui.interact(bell_rect, ui.id().with("gd_bell"), Sense::click());
            let pro_resp = ui.interact(pro_rect, ui.id().with("gd_pro"), Sense::click());
            let help_resp = ui.interact(help_rect, ui.id().with("gd_help"), Sense::click());
            let dots_resp = ui.interact(dots_rect, ui.id().with("gd_dots"), Sense::click());

            for (r, hovered) in [
                (star_rect, star_resp.hovered()),
                (bell_rect, bell_resp.hovered()),
                (help_rect, help_resp.hovered()),
                (dots_rect, dots_resp.hovered()),
            ] {
                painter.rect_filled(r, 18.0, if hovered { rgba(70, 73, 82, 180) } else { rgba(21, 24, 30, 118) });
                painter.rect_stroke(r, 18.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 22)), StrokeKind::Inside);
            }
            draw_star(&painter, star_c, 7.6, if game.favorite { YELLOW } else { WHITE }, game.favorite);
            draw_bell(&painter, bell_c, WHITE);
            // Mods guardados pill
            painter.rect_filled(pro_rect, 18.0, if pro_resp.hovered() { rgba(60, 64, 73, 170) } else { rgba(21, 24, 30, 118) });
            painter.rect_stroke(pro_rect, 18.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 22)), StrokeKind::Inside);
            let sw_r = Rect::from_center_size(pos2(pro_rect.left() + 24.0, ctrl_y), vec2(28.0, 16.0));
            let save_on = app.state.settings.save_mods_enabled;
            painter.rect_filled(sw_r, 8.0, if save_on { CYAN } else { rgba(255, 255, 255, 40) });
            let knob_x = if save_on { sw_r.right() - 8.0 } else { sw_r.left() + 8.0 };
            painter.circle_filled(pos2(knob_x, sw_r.center().y), 6.0, WHITE);
            painter.text(
                pos2(pro_rect.left() + 45.0, ctrl_y),
                Align2::LEFT_CENTER,
                crox_core::i18n::tr(lang, "Mods guardados", "Saved mods"),
                fid(10.8, FONT_BOLD),
                WHITE,
            );
            let pro_badge = Rect::from_min_size(pos2(pro_rect.right() - 38.0, ctrl_y - 7.5), vec2(28.0, 15.0));
            let pro_a = Color32::from_rgb(78, 205, 232);
            let pro_b = Color32::from_rgb(196, 98, 226);
            mesh_rect(&painter, pro_badge, pro_a, pro_a, pro_b, pro_b);
            painter.text(pro_badge.center(), Align2::CENTER_CENTER, "PRO", fid(8.2, FONT_EXTRA), WHITE);
            // Help pill
            painter.rect_filled(help_rect, 18.0, if help_resp.hovered() { rgba(70, 73, 82, 180) } else { rgba(21, 24, 30, 118) });
            painter.rect_stroke(help_rect, 18.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 22)), StrokeKind::Inside);
            painter.circle_stroke(pos2(help_rect.left() + 19.0, ctrl_y), 6.4, Stroke::new(1.6_f32, WHITE));
            painter.text(pos2(help_rect.left() + 19.0, ctrl_y - 0.5), Align2::CENTER_CENTER, "?", fid(10.0, FONT_BOLD), WHITE);
            painter.text(pos2(help_rect.left() + 32.0, ctrl_y), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "Ayuda", "Help"), fid(11.6, FONT_BOLD), WHITE);
            // Dots
            for dx in [-6.0, 0.0, 6.0] {
                painter.circle_filled(pos2(dots_c.x + dx, ctrl_y), 1.8, WHITE);
            }

            if star_resp.clicked() {
                if let Some(g) = app.state.find_game_mut(game_id) {
                    g.favorite = !g.favorite;
                }
                app.mark_dirty();
                // click feedback stays silent
            }
            if bell_resp.clicked() {
                if let Some(g) = app.state.find_game_mut(game_id) {
                    g.followed = !g.followed;
                }
                app.mark_dirty();
                // click feedback stays silent
            }
            if pro_resp.clicked() {
                app.state.settings.save_mods_enabled = !app.state.settings.save_mods_enabled;
                app.mark_dirty();
                // click feedback stays silent
            }
            if help_resp.clicked() {
                app.notify(
                    crox_core::i18n::tr(
                        lang,
                        "Perfiles locales de Crox: activa mods con sus interruptores o atajos F1–F9. No se inyecta memoria.",
                        "Crox local profiles: toggle mods with switches or F1–F9 hotkeys. No memory injection.",
                    ),
                    false,
                );
            }
            if dots_resp.clicked() {
                app.game_tab = GameTab::Tools;
            }
            if play_resp.clicked() {
                if is_session {
                    app.stop_session();
                } else {
                    app.start_session(game_id);
                }
            }
            let menu_id = ui.id().with("gd_play_menu");
            let mut menu_open = ui.memory(|m| m.data.get_temp::<bool>(menu_id).unwrap_or(false));
            if drop_resp.clicked() {
                menu_open = !menu_open;
                ui.memory_mut(|m| m.data.insert_temp(menu_id, menu_open));
            }

            ui.add_space(10.0);

            if app.game_tab != GameTab::Customize {
                let panel_h = (ui.available_height() - 4.0).clamp(340.0, 640.0);
                let (panel_rect, _) = ui.allocate_exact_size(vec2(full_w, panel_h), Sense::hover());
                render_context_tab(app, &mut *ui, &game, panel_rect);
                render_play_menu(app, &mut *ui, &game, game_id, play_rect, menu_open, is_session, menu_id);
                return;
            }

            // ───────────────────────── Toolbar ─────────────────────────
            let (tb_rect, _) = ui.allocate_exact_size(vec2(full_w, 34.0), Sense::hover());
            let chip_rect = Rect::from_min_size(pos2(tb_rect.left(), tb_rect.top() + 1.0), vec2(84.0, 32.0));
            let chip_resp = ui.interact(chip_rect, ui.id().with("gd_chip_all"), Sense::click());
            painter.rect_filled(chip_rect, 16.0, if chip_resp.hovered() { Color32::from_rgb(228, 232, 238) } else { WHITE });
            draw_grid_icon(&painter, Rect::from_center_size(pos2(chip_rect.left() + 21.0, chip_rect.center().y), vec2(16.0, 16.0)), INK);
            painter.text(pos2(chip_rect.left() + 36.0, chip_rect.center().y), Align2::LEFT_CENTER, "Todos", fid(12.6, FONT_BOLD), INK);
            if chip_resp.clicked() {
                app.selected_category = None;
                app.pinned_only = false;
                app.game_mod_search.clear();
            }
            let search_w = 360.0_f32.min((full_w * 0.42).max(240.0));
            let search_rect = Rect::from_min_size(pos2(tb_rect.left() + (full_w - search_w) * 0.5 - 40.0, tb_rect.top()), vec2(search_w, 32.0));
            painter.rect_filled(search_rect, 10.0, rgba(255, 255, 255, 26));
            painter.rect_stroke(search_rect, 10.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 28)), StrokeKind::Inside);
            draw_magnifier(&painter, pos2(search_rect.left() + 17.0, search_rect.center().y), rgba(255, 255, 255, 215));
            let filter_rect = Rect::from_center_size(pos2(search_rect.right() + 26.0, tb_rect.top() + 17.0), vec2(32.0, 32.0));
            let filter_resp = ui.interact(filter_rect, ui.id().with("gd_filter"), Sense::click());
            painter.rect_filled(filter_rect, 16.0, if app.pinned_only { CYAN } else if filter_resp.hovered() { rgba(100, 104, 114, 200) } else { rgba(255, 255, 255, 26) });
            draw_filter_icon(&painter, filter_rect, if app.pinned_only { INK } else { WHITE });
            if filter_resp.clicked() {
                app.pinned_only = !app.pinned_only;
            }
            let add_rect = Rect::from_min_size(pos2(search_rect.right() + 52.0, tb_rect.top()), vec2(66.0, 32.0));
            let add_resp = ui.interact(add_rect, ui.id().with("gd_add_mod"), Sense::click());
            painter.rect_filled(add_rect, 9.0, if add_resp.hovered() { Color32::from_rgb(246, 255, 96) } else { YELLOW });
            painter.text(add_rect.center(), Align2::CENTER_CENTER, "+ Mod", fid(12.2, FONT_BOLD), INK);
            if add_resp.clicked() {
                app.show_add_mod_modal = true;
            }
            let hint = format!(
                "{} {} mods",
                crox_core::i18n::tr(lang, "Buscar entre", "Search among"),
                total_mods
            );
            let edit_rect = Rect::from_min_max(pos2(search_rect.left() + 32.0, search_rect.top() + 2.0), pos2(search_rect.right() - 8.0, search_rect.bottom() - 2.0));
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(edit_rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            child.add(
                egui::TextEdit::singleline(&mut app.game_mod_search)
                    .id(ui.id().with("gd_mod_search_edit"))
                    .frame(false)
                    .desired_width(edit_rect.width())
                    .margin(egui::Margin::symmetric(0, 5))
                    .hint_text(egui::RichText::new(hint).size(13.2).color(rgba(255, 255, 255, 190)))
                    .font(fid(13.2, FONT_SEMI))
                    .text_color(WHITE),
            );

            ui.add_space(12.0);

            // ───────────────────────── Filter mods ─────────────────────────
            let query = app.game_mod_search.trim().to_lowercase();
            let mut groups: Vec<(ModCategory, Vec<ModEntry>)> = Vec::new();
            for cat in ModCategory::ALL {
                let items: Vec<ModEntry> = game
                    .mods
                    .iter()
                    .filter(|m| {
                        m.category == cat
                            && (!app.pinned_only || m.pinned)
                            && (query.is_empty()
                                || m.name_es.to_lowercase().contains(&query)
                                || m.name_en.to_lowercase().contains(&query)
                                || m.description_es.to_lowercase().contains(&query)
                                || m.description_en.to_lowercase().contains(&query))
                    })
                    .cloned()
                    .collect();
                if !items.is_empty() {
                    groups.push((cat, items));
                }
            }
            let collapsed_key = ui.id().with("gd_collapsed_groups");
            let mut collapsed: HashSet<String> = ui
                .memory(|m| m.data.get_temp(collapsed_key).unwrap_or_default());
            let mut mods_h = 12.0_f32;
            for (cat, items) in &groups {
                mods_h += 38.0;
                if !collapsed.contains(&format!("{:?}", cat)) {
                    mods_h += items.len() as f32 * 36.0;
                }
                mods_h += 8.0;
            }
            if groups.is_empty() {
                mods_h = 128.0;
            }
            let right_h = 472.0_f32.max(112.0 + 16.0 + 220.0);

            let (cols_rect, _) = ui.allocate_exact_size(vec2(full_w, mods_h.max(right_h)), Sense::hover());
            let left_rect = Rect::from_min_size(cols_rect.min, vec2(left_w, mods_h));
            let right_rect = Rect::from_min_size(pos2(cols_rect.left() + left_w + GAP, cols_rect.top()), vec2(right_w, right_h));

            // ───────────────────────── Left: mods panel ─────────────────────────
            let le = ui.new_child(
                UiBuilder::new()
                    .max_rect(left_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let lp = le.painter().clone();
            lp.rect_filled(left_rect, 14.0, rgba(17, 20, 25, 198));
            lp.rect_stroke(left_rect, 14.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 16)), StrokeKind::Inside);
            let mut actions: Vec<ModAction> = Vec::new();
            if groups.is_empty() {
                lp.text(
                    pos2(left_rect.center().x, left_rect.top() + 58.0),
                    Align2::CENTER_CENTER,
                    crox_core::i18n::tr(lang, "No hay mods que coincidan con este filtro.", "No mods match this filter."),
                    fid(13.5, FONT_SEMI),
                    rgba(255, 255, 255, 170),
                );
            }
            let mut y = left_rect.top() + 8.0;
            let active_capture = app.capturing_hotkey.clone();
            for (cat, items) in &groups {
                let cat_key = format!("{:?}", cat);
                let is_collapsed = collapsed.contains(&cat_key);
                let header_rect = Rect::from_min_size(pos2(left_rect.left(), y), vec2(left_rect.width(), 38.0));
                let h_resp = le.interact(header_rect, le.id().with(("gd_group", cat_key.clone())), Sense::click());
                if h_resp.hovered() {
                    lp.rect_filled(Rect::from_min_size(header_rect.min + vec2(6.0, 2.0), vec2(header_rect.width() - 12.0, 34.0)), 8.0, rgba(255, 255, 255, 10));
                }
                draw_cat_icon(&lp, pos2(left_rect.left() + 24.0, header_rect.center().y), *cat, WHITE);
                let cat_label = cat.label(lang);
                lp.text(pos2(left_rect.left() + 42.0, header_rect.center().y), Align2::LEFT_CENTER, cat_label, fid(13.8, FONT_BOLD), WHITE);
                let cw = le.painter().layout_no_wrap(cat_label.to_string(), fid(13.8, FONT_BOLD), WHITE).size().x;
                lp.text(pos2(left_rect.left() + 48.0 + cw, header_rect.center().y + 1.0), Align2::LEFT_CENTER, format!("{}", items.len()), fid(10.8, FONT_SEMI), rgba(255, 255, 255, 105));
                draw_chevron(&lp, pos2(header_rect.right() - 21.0, header_rect.center().y), !is_collapsed, rgba(255, 255, 255, 160), 4.0);
                if h_resp.clicked() {
                    if is_collapsed {
                        collapsed.remove(&cat_key);
                    } else {
                        collapsed.insert(cat_key.clone());
                    }
                }
                y += 38.0;
                if !is_collapsed {
                    for m in items {
                        let row_rect = Rect::from_min_size(pos2(left_rect.left(), y), vec2(left_rect.width(), 36.0));
                        let row_resp = le.interact(row_rect, le.id().with(("gd_row", m.id.clone())), Sense::hover());
                        if row_resp.hovered() {
                            lp.rect_filled(Rect::from_min_size(row_rect.min + vec2(2.0, 0.0), vec2(row_rect.width() - 4.0, 35.0)), 8.0, rgba(255, 255, 255, 11));
                            lp.rect_filled(Rect::from_min_size(row_rect.min + vec2(2.0, 0.0), vec2(2.0, 35.0)), 1.0, rgba(accent.r(), accent.g(), accent.b(), 180));
                        }
                        let cy = row_rect.center().y;
                        draw_bolt(&lp, pos2(row_rect.left() + 22.0, cy), rgba(255, 255, 255, 155));
                        let right = row_rect.right();
                        let trash_c = pos2(right - 21.0, cy);
                        let pin_c = pos2(right - 49.0, cy);
                        let trash_rect = Rect::from_center_size(trash_c, vec2(20.0, 24.0));
                        let pin_rect = Rect::from_center_size(pin_c, vec2(20.0, 24.0));
                        let trash_resp = le.interact(trash_rect, le.id().with(("gd_del", m.id.clone())), Sense::click());
                        let pin_resp = le.interact(pin_rect, le.id().with(("gd_pin", m.id.clone())), Sense::click());
                        let hover_row = row_resp.hovered();
                        draw_pin(&lp, pin_rect, if m.pinned { YELLOW } else if pin_resp.hovered() { rgba(255, 255, 255, 190) } else if hover_row { rgba(255, 255, 255, 135) } else { rgba(255, 255, 255, 0) }, m.pinned);
                        draw_trash(&lp, trash_rect, if trash_resp.hovered() { rgba(255, 120, 120, 230) } else if hover_row { rgba(255, 255, 255, 150) } else { rgba(255, 255, 255, 0) });
                        if pin_resp.clicked() {
                            actions.push(ModAction::Pin(m.id.clone()));
                        }
                        if trash_resp.clicked() {
                            actions.push(ModAction::Delete(m.id.clone()));
                        }
                        // name
                        let name = if lang == crox_core::model::Language::Es { &m.name_es } else { &m.name_en };
                        let name_max = (row_rect.width() - 38.0 - 304.0).max(80.0);
                        let name_galley = truncated_galley(&lp, name, fid(13.2, FONT_BOLD), WHITE, name_max.max(80.0));
                        let nw = name_galley.size().x;
                        lp.galley(pos2(row_rect.left() + 38.0, cy - name_galley.size().y * 0.5 - 0.5), name_galley, WHITE);
                        if m.tier == 'A' {
                            let info_c = pos2(row_rect.left() + 38.0 + nw + 11.0, cy);
                            let info_rect = Rect::from_center_size(info_c, vec2(20.0, 20.0));
                            let info_resp = le.interact(info_rect, le.id().with(("gd_info", m.id.clone())), Sense::click());
                            draw_info(&lp, info_c, if info_resp.hovered() { rgba(255, 255, 130, 255) } else { YELLOW });
                            let info_resp = info_resp.on_hover_text(crox_core::i18n::tr(lang, "Qué hace y cómo está configurado (clic para ver)", "What it does and how it is configured (click to view)"));
                            if info_resp.clicked() { actions.push(ModAction::Info(m.id.clone())); }
                        }
                        // controls
                        let seg_x = right - 262.0;
                        match &m.kind {
                            ModKind::Toggle { enabled } => {
                                let tr = Rect::from_min_size(pos2(seg_x, cy - 12.0), vec2(64.0, 24.0));
                                lp.rect_filled(tr, 7.0, rgba(8, 10, 14, 100));
                                let off_rect = Rect::from_min_max(tr.min, pos2(tr.center().x, tr.max.y));
                                let on_rect = Rect::from_min_max(pos2(tr.center().x, tr.min.y), tr.max);
                                let off_resp = le.interact(off_rect, le.id().with(("gd_off", m.id.clone())), Sense::click());
                                let on_resp = le.interact(on_rect, le.id().with(("gd_on", m.id.clone())), Sense::click());
                                if *enabled {
                                    lp.rect_filled(on_rect, 6.5, CYAN);
                                    lp.text(off_rect.center(), Align2::CENTER_CENTER, "OFF", fid(10.2, FONT_BOLD), rgba(255, 255, 255, 125));
                                    lp.text(on_rect.center(), Align2::CENTER_CENTER, "ON", fid(10.2, FONT_BOLD), INK);
                                } else {
                                    lp.rect_filled(off_rect, 6.5, if off_resp.hovered() { rgba(120, 124, 134, 230) } else { rgba(94, 98, 108, 220) });
                                    lp.text(off_rect.center(), Align2::CENTER_CENTER, "OFF", fid(10.2, FONT_BOLD), WHITE);
                                    lp.text(on_rect.center(), Align2::CENTER_CENTER, "ON", fid(10.2, FONT_BOLD), rgba(255, 255, 255, 135));
                                }
                                if off_resp.clicked() && *enabled {
                                    actions.push(ModAction::Toggle(m.id.clone(), false));
                                }
                                if on_resp.clicked() && !*enabled {
                                    actions.push(ModAction::Toggle(m.id.clone(), true));
                                }
                            }
                            ModKind::Numeric { value, min, max, step, unit } => {
                                let minus = Rect::from_center_size(pos2(seg_x + 10.0, cy), vec2(20.0, 24.0));
                                let val_rect = Rect::from_center_size(pos2(seg_x + 52.0, cy), vec2(44.0, 24.0));
                                let plus = Rect::from_center_size(pos2(seg_x + 94.0, cy), vec2(20.0, 24.0));
                                let m_resp = le.interact(minus, le.id().with(("gd_minus", m.id.clone())), Sense::click());
                                let p_resp = le.interact(plus, le.id().with(("gd_plus", m.id.clone())), Sense::click());
                                lp.rect_filled(minus, 6.0, if m_resp.hovered() { rgba(255, 255, 255, 38) } else { rgba(8, 10, 14, 100) });
                                lp.rect_filled(plus, 6.0, if p_resp.hovered() { rgba(255, 255, 255, 38) } else { rgba(8, 10, 14, 100) });
                                lp.text(minus.center(), Align2::CENTER_CENTER, "−", fid(12.0, FONT_BOLD), WHITE);
                                lp.text(plus.center(), Align2::CENTER_CENTER, "+", fid(12.0, FONT_BOLD), WHITE);
                                lp.rect_filled(val_rect, 6.0, rgba(8, 10, 14, 130));
                        let val_txt = numeric_label(*value, *step, unit);
                                lp.text(val_rect.center(), Align2::CENTER_CENTER, val_txt, fid(11.2, FONT_BOLD), WHITE);
                                if m_resp.clicked() {
                                    actions.push(ModAction::Numeric(m.id.clone(), (*value - *step).max(*min)));
                                }
                                if p_resp.clicked() {
                                    actions.push(ModAction::Numeric(m.id.clone(), (*value + *step).min(*max)));
                                }
                            }
                            ModKind::Action { count, .. } => {
                                let apply_rect = Rect::from_min_size(pos2(seg_x, cy - 11.0), vec2(66.0, 22.0));
                                let a_resp = le.interact(apply_rect, le.id().with(("gd_apply", m.id.clone())), Sense::click());
                                lp.rect_filled(apply_rect, 6.0, if a_resp.hovered() { Color32::from_rgb(246, 255, 96) } else { YELLOW });
                                lp.text(apply_rect.center(), Align2::CENTER_CENTER, format!("Aplicar · {}", count), fid(9.8, FONT_BOLD), INK);
                                if a_resp.clicked() {
                                    actions.push(ModAction::ActionRun(m.id.clone()));
                                }
                            }
                        }
                        // hotkey pill
                        let hotkey_rect = Rect::from_min_size(pos2(right - 152.0, cy - 13.0), vec2(84.0, 26.0));
                        let hk_resp = le.interact(hotkey_rect, le.id().with(("gd_hk", m.id.clone())), Sense::click());
                        let is_capturing = active_capture
                            .as_ref()
                            .map(|(gid, mid)| gid == game_id && mid == &m.id)
                            .unwrap_or(false);
                        lp.rect_filled(hotkey_rect, 7.0, if is_capturing { rgba(30, 66, 72, 235) } else if hk_resp.hovered() { rgba(70, 74, 84, 215) } else { rgba(42, 46, 55, 205) });
                        lp.rect_stroke(hotkey_rect, 7.0, Stroke::new(1.0_f32, if is_capturing { CYAN } else { rgba(255, 255, 255, 18) }), StrokeKind::Inside);
                        let hk_txt = if is_capturing {
                            crox_core::i18n::tr(lang, "Pulsa tecla…", "Press key…").to_string()
                        } else {
                            m.hotkey.clone()
                        };
                        let hk_font = fid(10.6, FONT_BOLD);
                        let hk_galley = truncated_galley(&lp, &hk_txt, hk_font, WHITE, 74.0);
                        lp.galley(pos2(hotkey_rect.center().x - hk_galley.size().x * 0.5, hotkey_rect.center().y - hk_galley.size().y * 0.5), hk_galley, WHITE);
                        if hk_resp.clicked() {
                            actions.push(ModAction::Capture(m.id.clone()));
                        }
                        y += 36.0;
                    }
                }
                y += 8.08;
            }
            le.memory_mut(|m| m.data.insert_temp(collapsed_key, collapsed));

            // ───────────────────────── Right column ─────────────────────────
            let re = ui.new_child(
                UiBuilder::new()
                    .max_rect(right_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let rp = re.painter().clone();
            let map_rect = Rect::from_min_size(right_rect.min, vec2(right_w, 112.0));
            let map_resp = re.interact(map_rect, re.id().with("gd_minimap"), Sense::click());
            rp.rect_filled(map_rect, 12.0, Color32::from_rgb(7, 9, 13));
            let clipped = rp.with_clip_rect(map_rect.shrink(1.5));
            let seed: u32 = game.id.bytes().fold(2166136261u32, |a, b| a.wrapping_mul(16777619) ^ b as u32);
            let cell = 13.0_f32;
            let cols = (map_rect.width() / cell).ceil() as i32 + 1;
            let rows = (map_rect.height() / cell).ceil() as i32 + 1;
            for gy in 0..rows {
                for gx in 0..cols {
                    let h = hash2(gx, gy, seed);
                    let in_left_tower = gx <= 3 && gy >= 2;
                    let in_right_room = gx >= (cols - 12).max(10) && gy <= 3;
                    if in_left_tower || in_right_room || h % 7 < 4 {
                        let shade = (h % 4) as u8;
                        let (r, g, b) = if in_left_tower || in_right_room {
                            (26 + shade * 5, 30 + shade * 5, 37 + shade * 6)
                        } else {
                            (10 + shade * 3, 13 + shade * 3, 18 + shade * 4)
                        };
                        let cr = Rect::from_min_size(
                            pos2(map_rect.left() + gx as f32 * cell, map_rect.top() + gy as f32 * cell),
                            vec2(cell - 1.2, cell - 1.2),
                        );
                        clipped.rect_filled(cr, 1.5, Color32::from_rgb(r, g, b));
                        if h % 11 == 0 {
                            clipped.line_segment([cr.left_top() + vec2(2.0, 1.2), cr.right_top() + vec2(-2.0, 1.2)], Stroke::new(1.0_f32, rgba(120, 140, 160, 55)));
                        }
                    }
                }
            }
            // corridor line and dim structures
            clipped.line_segment([pos2(map_rect.left() + 62.0, map_rect.top() + 68.0), pos2(map_rect.left() + 166.0, map_rect.top() + 68.0)], Stroke::new(2.0_f32, rgba(90, 100, 112, 80)));
            clipped.line_segment([pos2(map_rect.left() + map_rect.width() * 0.67, map_rect.top() + 42.0), pos2(map_rect.left() + map_rect.width() * 0.67, map_rect.top() + 86.0)], Stroke::new(2.0_f32, rgba(90, 100, 112, 70)));
            // top gradient
            rp.rect_filled(Rect::from_min_size(map_rect.min, vec2(map_rect.width(), 42.0)), 0.0, rgba(8, 10, 14, 150));
            draw_pin(&rp, Rect::from_center_size(pos2(map_rect.left() + 19.0, map_rect.top() + 24.0), vec2(16.0, 16.0)), WHITE, true);
            let map_title = format!("{} {}", crox_core::i18n::tr(lang, "Mapa de", "Map of"), game.title.split(':').next().unwrap_or(&game.title).trim());
            let mt_galley = truncated_galley(&rp, &map_title, fid(12.8, FONT_BOLD), WHITE, 190.0);
            rp.galley(pos2(map_rect.left() + 32.0, map_rect.top() + 15.0), mt_galley, WHITE);
            draw_chevron(&rp, pos2(map_rect.left() + 240.0, map_rect.top() + 24.0), true, rgba(255, 255, 255, 210), 4.2);
            // expand corners
            for (cx, cy, dx, dy) in [
                (map_rect.right() - 25.0, map_rect.top() + 18.0, 1.0, 1.0),
                (map_rect.right() - 16.0, map_rect.top() + 18.0, -1.0, 1.0),
                (map_rect.right() - 25.0, map_rect.top() + 27.0, 1.0, -1.0),
                (map_rect.right() - 16.0, map_rect.top() + 27.0, -1.0, -1.0),
            ] {
                rp.line_segment([pos2(cx, cy), pos2(cx + 4.0 * dx, cy)], Stroke::new(1.5_f32, WHITE));
                rp.line_segment([pos2(cx, cy), pos2(cx, cy + 4.0 * dy)], Stroke::new(1.5_f32, WHITE));
            }
            // pins from real map
            let pin_colors = [
                Color32::from_rgb(255, 114, 206),
                Color32::from_rgb(255, 226, 100),
                Color32::from_rgb(210, 130, 255),
                Color32::from_rgb(112, 230, 255),
            ];
            // When a game has no saved pins yet, draw three subtle points of interest so the
            // minimap keeps Wand's exploratory character instead of appearing empty.
            let demo_pins: Vec<(String, f32, f32)> = if pins.is_empty() {
                vec![("Zona de interés".into(), 0.27, 0.51), ("Zona de interés".into(), 0.37, 0.60), ("Zona de interés".into(), 0.45, 0.72)]
            } else {
                Vec::new()
            };
            let shown_pins: Vec<(String, f32, f32)> = if pins.is_empty() {
                demo_pins
            } else {
                pins.iter().take(5).map(|(l, x, y)| (l.clone(), *x, *y)).collect()
            };
            for (i, (label, px, py)) in shown_pins.into_iter().enumerate() {
                let mx = map_rect.left() + 18.0 + px.clamp(0.0, 1.0) * (map_rect.width() - 50.0);
                let my = map_rect.top() + 44.0 + py.clamp(0.0, 1.0) * (map_rect.height() - 68.0);
                rp.circle_filled(pos2(mx, my), 6.0, rgba(0, 0, 0, 90));
                draw_pin(&rp, Rect::from_center_size(pos2(mx, my), vec2(14.0, 16.0)), pin_colors[i % pin_colors.len()], true);
                let _ = label;
            }
            // little crox wordmark bottom-right
            let wm = Rect::from_min_size(pos2(map_rect.right() - 60.0, map_rect.bottom() - 21.0), vec2(46.0, 7.5));
            if let Some(tex) = app.art.logo.as_ref() {
                rp.image(tex.id(), wm, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), rgba(255, 255, 255, 210));
            } else {
                rp.text(wm.center(), Align2::CENTER_CENTER, "CROX", fid(8.0, FONT_EXTRA), WHITE);
            }
            if map_resp.hovered() {
                rp.rect_stroke(map_rect, 12.0, Stroke::new(1.2_f32, rgba(255, 255, 255, 70)), StrokeKind::Inside);
            }
            if map_resp.clicked() {
                app.selected_map_game = game.id.clone();
                app.game_tab = GameTab::Map;
            }

            // Lower panel
            let lower = Rect::from_min_size(pos2(right_rect.left(), right_rect.top() + 112.0 + 16.0), vec2(right_w, right_h - 128.0));
            rp.rect_filled(lower, 12.0, rgba(18, 20, 25, 196));
            rp.rect_stroke(lower, 12.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 14)), StrokeKind::Inside);
            let lx = lower.left() + 16.0;
            let mut ly = lower.top() + 16.0;
            rp.text(pos2(lx, ly), Align2::LEFT_TOP, crox_core::i18n::tr(lang, "Resumen de sesión", "Session summary"), fid(14.2, FONT_BOLD), WHITE);
            ly += 24.0;
            rp.text(pos2(lx, ly), Align2::LEFT_TOP, crox_core::i18n::tr(lang, "Datos locales de este juego", "Local data for this game"), fid(11.0, FONT_SEMI), rgba(255, 255, 255, 120));
            ly += 26.0;
            let stats: [(&str, String); 5] = [
                (crox_core::i18n::tr(lang, "Tiempo total", "Total time"), format!("{} min", game.total_play_minutes)),
                (crox_core::i18n::tr(lang, "Mods activos", "Active mods"), format!("{} / {}", active_mods, total_mods)),
                (crox_core::i18n::tr(lang, "Sesiones", "Sessions"), format!("{}", sessions_count)),
                (crox_core::i18n::tr(lang, "Momentos guardados", "Saved highlights"), format!("{}", clips_count)),
                (crox_core::i18n::tr(lang, "Plataforma", "Platform"), game.platform.clone()),
            ];
            for (label, value) in stats {
                let row = Rect::from_min_size(pos2(lx, ly), vec2(lower.width() - 32.0, 30.0));
                rp.text(pos2(row.left(), row.center().y), Align2::LEFT_CENTER, label, fid(12.0, FONT_SEMI), rgba(255, 255, 255, 165));
                rp.text(pos2(row.right(), row.center().y), Align2::RIGHT_CENTER, &value, fid(12.0, FONT_BOLD), WHITE);
                rp.line_segment([pos2(row.left(), row.bottom() - 0.5), pos2(row.right(), row.bottom() - 0.5)], Stroke::new(1.0_f32, rgba(255, 255, 255, 13)));
                ly += 30.0;
            }
            // Session / real memory-engine state line (never claims a connection that is not active).
            let (st_txt, st_color) = if is_session {
                if let Some(info) = app.runtime.info() {
                    (format!("Motor real · PID {} · {} parche(s) activo(s)", info.pid, info.active_mods), rgba(80, 230, 225, 235))
                } else if app.runtime_attach_blocked {
                    (crox_core::i18n::tr(lang, "Sesión sin motor: versión sin perfil verificado.", "Session without engine: unverified build.").to_string(), rgba(255, 196, 92, 230))
                } else {
                    (crox_core::i18n::tr(lang, "Sesión activa · esperando proceso del juego…", "Session active · waiting for game process…").to_string(), rgba(255, 255, 255, 150))
                }
            } else {
                (crox_core::i18n::tr(lang, "Sin sesión activa. Pulsa Jugar para iniciarla.", "No active session. Press Play to start.").to_string(), rgba(255, 255, 255, 140))
            };
            rp.text(pos2(lx, (ly + 8.0).min(lower.bottom() - 84.0)), Align2::LEFT_TOP, st_txt, fid(11.2, FONT_SEMI), st_color);
            // Bottom PRO banner
            let banner_h = 56.0;
            let banner = Rect::from_min_max(pos2(lower.left(), lower.bottom() - banner_h), lower.max);
            rp.line_segment([pos2(banner.left() + 14.0, banner.top()), pos2(banner.right() - 14.0, banner.top())], Stroke::new(1.0_f32, rgba(255, 255, 255, 18)));
            let promo = crox_core::i18n::tr(lang, "Elimina anuncios con Crox", "Remove ads with Crox");
            rp.text(pos2(lx, banner.center().y), Align2::LEFT_CENTER, promo, fid(12.2, FONT_BOLD), WHITE);
            let pw = rp.layout_no_wrap(promo.to_string(), fid(12.2, FONT_BOLD), WHITE).size().x;
            let pb = Rect::from_min_size(pos2(lx + pw + 7.0, banner.center().y - 7.5), vec2(27.0, 15.0));
            mesh_rect(&rp, pb, pro_a, pro_a, pro_b, pro_b);
            rp.text(pb.center(), Align2::CENTER_CENTER, "PRO", fid(8.0, FONT_EXTRA), WHITE);
            let cta = Rect::from_min_size(pos2(banner.right() - 14.0 - 112.0, banner.center().y - 15.0), vec2(112.0, 30.0));
            let cta_resp = re.interact(cta, re.id().with("gd_cta_pro"), Sense::click());
            rp.rect_filled(cta, 15.0, if cta_resp.hovered() { rgba(255, 255, 255, 28) } else { rgba(0, 0, 0, 0) });
            rp.rect_stroke(cta, 15.0, Stroke::new(1.2_f32, rgba(255, 255, 255, 170)), StrokeKind::Inside);
            rp.text(cta.center(), Align2::CENTER_CENTER, "CAMBIA A PRO →", fid(9.6, FONT_EXTRA), WHITE);
            if cta_resp.clicked() {
                app.show_pro_modal = true;
            }

            // ───────────────────────── Apply collected actions ─────────────────────────
            for action in actions {
                match action {
                    ModAction::Toggle(mid, enabled) => {
                        // Motor real: mismo camino verificado que en la vista compacta.
                        app.set_mod_toggle(game_id, &mid, enabled);
                    }
                    ModAction::Numeric(mid, val) => {
                        let mut name = String::new();
                        if let Some(g) = app.state.find_game_mut(game_id) {
                            if let Some(m) = g.mods.iter_mut().find(|m| m.id == mid) {
                                let old = match &m.kind { ModKind::Numeric { value, .. } => *value, _ => val };
                                if let ModKind::Numeric { value, .. } = &mut m.kind { *value = val; }
                                name = if lang == crox_core::model::Language::Es { m.name_es.clone() } else { m.name_en.clone() };
                                app.cue(if val > old { AudioCue::Increase } else { AudioCue::Decrease });
                            }
                        }
                        app.mark_dirty();
                        app.notify(format!("{}: {:.2}", name, val), false);
                    }
                    ModAction::ActionRun(mid) => {
                        let mut name = String::new();
                        let mut count = 0u32;
                        let mut tier = 'B';
                        if let Some(g) = app.state.find_game_mut(game_id) {
                            if let Some(m) = g.mods.iter_mut().find(|m| m.id == mid) {
                                if let ModKind::Action { last_triggered, count: c } = &mut m.kind {
                                    *c += 1;
                                    count = *c;
                                    *last_triggered = Some(chrono::Local::now().format("%H:%M:%S").to_string());
                                }
                                name = if lang == crox_core::model::Language::Es { m.name_es.clone() } else { m.name_en.clone() };
                                tier = m.tier;
                            }
                        }
                        app.mark_dirty();
                        app.cue(AudioCue::Execute);
                        app.notify(format!("{} (#{})", name, count), false);
                        if tier == 'A' && app.state.settings.auto_highlights_enabled {
                            app.trigger_clip_event(&game.title, &format!("{} — {}", game.title, name), 'A', vec![name]);
                        }
                    }
                    ModAction::Pin(mid) => {
                        if let Some(g) = app.state.find_game_mut(game_id) {
                            if let Some(m) = g.mods.iter_mut().find(|m| m.id == mid) {
                                m.pinned = !m.pinned;
                            }
                        }
                        app.mark_dirty();
                        // click feedback stays silent
                    }
                    ModAction::Delete(mid) => {
                        let mut removed = String::new();
                        if let Some(g) = app.state.find_game_mut(game_id) {
                            if let Some(pos) = g.mods.iter().position(|m| m.id == mid) {
                                let m = g.mods.remove(pos);
                                removed = if lang == crox_core::model::Language::Es { m.name_es } else { m.name_en };
                            }
                        }
                        if !removed.is_empty() {
                            app.notify(format!("{}: {}", removed, crox_core::i18n::tr(lang, "eliminado", "removed")), false);
                            app.mark_dirty();
                        }
                    }
                    ModAction::Capture(mid) => {
                        app.capturing_hotkey = Some((game.id.clone(), mid));
                        app.notify(crox_core::i18n::tr(lang, "Pulsa una tecla para el atajo (Esc cancela).", "Press a key for the shortcut (Esc cancels)."), false);
                    }
                    ModAction::Info(mid) => {
                        app.mod_info_id = Some(mid);
                    }
                }
            }

            // ───────────────────────── Play dropdown popup ─────────────────────────
            if menu_open {
                let mut close_menu = false;
                egui::Area::new(egui::Id::new("crox_game_play_menu"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(pos2(play_rect.left(), play_rect.bottom() + 6.0))
                    .show(&ctx, |ui| {
                        egui::Frame::new()
                            .fill(Color32::from_rgb(45, 48, 56))
                            .stroke(Stroke::new(1.0_f32, rgba(255, 255, 255, 26)))
                            .corner_radius(10.0)
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_width(214.0);
                                if ui.button(crox_core::i18n::tr(lang, "Iniciar sesión de juego", "Start game session")).clicked() {
                                    close_menu = true;
                                    if !is_session { app.start_session(game_id); }
                                }
                                if ui.button(crox_core::i18n::tr(lang, "Detener sesión", "Stop session")).clicked() {
                                    close_menu = true;
                                    if is_session { app.stop_session(); }
                                }
                                if ui.button(crox_core::i18n::tr(lang, "Abrir carpeta del juego", "Open game folder")).clicked() {
                                    close_menu = true;
                                    if let Some(dir) = &game.install_dir {
                                        let _ = std::process::Command::new("explorer").arg(dir).spawn();
                                    }
                                }
                            });
                    });
                if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    close_menu = true;
                }
                if close_menu {
                    ui.memory_mut(|m| m.data.insert_temp(menu_id, false));
                }
            }
        });
}
