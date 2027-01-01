use std::collections::HashSet;

use crox_core::model::{ModCategory, ModEntry, ModKind};
use crox_process::AudioCue;
use egui::{
    pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder,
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

fn draw_bell(p: &egui::Painter, c: Pos2, color: Color32, filled: bool) {
    let pts = vec![
        pos2(c.x - 5.4, c.y + 3.8),
        pos2(c.x - 4.9, c.y + 1.0),
        pos2(c.x - 3.9, c.y - 2.5),
        pos2(c.x - 2.4, c.y - 4.4),
        pos2(c.x, c.y - 5.2),
        pos2(c.x + 2.4, c.y - 4.4),
        pos2(c.x + 3.9, c.y - 2.5),
        pos2(c.x + 4.9, c.y + 1.0),
        pos2(c.x + 5.4, c.y + 3.8),
    ];
    if filled {
        p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        p.rect_filled(Rect::from_center_size(pos2(c.x, c.y + 4.3), vec2(13.0, 2.0)), 2.0, color);
        p.rect_filled(Rect::from_center_size(pos2(c.x, c.y - 6.0), vec2(3.2, 2.6)), 1.0, color);
        p.circle_filled(pos2(c.x, c.y + 6.6), 1.7, color);
    } else {
        // Campana en contorno (OFF): silueta hueca con badajo y remate superior.
        p.add(egui::Shape::line(pts.clone(), Stroke::new(1.6_f32, color)));
        p.line_segment([pos2(c.x - 5.4, c.y + 3.8), pos2(c.x + 5.4, c.y + 3.8)], Stroke::new(1.6_f32, color));
        p.rect_stroke(Rect::from_center_size(pos2(c.x, c.y - 6.0), vec2(3.2, 2.6)), 1.0, Stroke::new(1.3_f32, color), StrokeKind::Inside);
        p.circle_stroke(pos2(c.x, c.y + 6.2), 1.7, Stroke::new(1.4_f32, color));
    }
}

fn draw_lock(p: &egui::Painter, c: Pos2, color: Color32, unlocked: bool) {
    let body = Rect::from_center_size(pos2(c.x, c.y + 2.0), vec2(10.0, 8.0));
    if unlocked {
        p.rect_stroke(body, 2.0, Stroke::new(1.5_f32, color), StrokeKind::Inside);
        p.add(egui::Shape::line(
            vec![pos2(c.x - 2.8, c.y - 2.0), pos2(c.x - 2.8, c.y - 4.4), pos2(c.x - 1.4, c.y - 5.8), pos2(c.x + 1.0, c.y - 5.8), pos2(c.x + 2.4, c.y - 4.0)],
            Stroke::new(1.5_f32, color),
        ));
    } else {
        p.rect_filled(body, 2.0, color);
        p.add(egui::Shape::line(
            vec![pos2(c.x - 3.4, c.y - 2.0), pos2(c.x - 3.4, c.y - 4.2), pos2(c.x - 2.0, c.y - 5.7), pos2(c.x, c.y - 6.2), pos2(c.x + 2.0, c.y - 5.7), pos2(c.x + 3.4, c.y - 4.2), pos2(c.x + 3.4, c.y - 2.0)],
            Stroke::new(1.6_f32, color),
        ));
    }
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
    let s = r.width().min(r.height()).clamp(12.0, 18.0) / 15.0;
    // Pin vertical (estilo Wand): cabeza, cuello, base y aguja hacia abajo.
    let needle_stroke = Stroke::new((1.5 * s).clamp(1.15, 1.9), color);
    let head = Rect::from_center_size(pos2(c.x, c.y - 5.2 * s), vec2(8.6 * s, 2.8 * s));
    if filled {
        p.rect_filled(head, 1.2 * s, color);
        p.add(Shape::convex_polygon(
            vec![pos2(c.x - 3.1 * s, c.y - 3.6 * s), pos2(c.x + 3.1 * s, c.y - 3.6 * s), pos2(c.x + 4.3 * s, c.y + 1.0 * s), pos2(c.x - 4.3 * s, c.y + 1.0 * s)],
            color,
            Stroke::NONE,
        ));
        p.rect_filled(Rect::from_center_size(pos2(c.x, c.y + 1.8 * s), vec2(10.0 * s, 2.2 * s)), 1.0 * s, color);
        p.line_segment([pos2(c.x, c.y + 2.6 * s), pos2(c.x, c.y + 6.8 * s)], needle_stroke);
    } else {
        p.rect_stroke(head, 1.2 * s, Stroke::new((1.4 * s).clamp(1.05, 1.7), color), StrokeKind::Inside);
        p.add(Shape::line(
            vec![pos2(c.x - 3.0 * s, c.y - 3.8 * s), pos2(c.x - 4.2 * s, c.y + 1.0 * s), pos2(c.x + 4.2 * s, c.y + 1.0 * s), pos2(c.x + 3.0 * s, c.y - 3.8 * s)],
            Stroke::new((1.4 * s).clamp(1.05, 1.7), color),
        ));
        p.line_segment([pos2(c.x - 4.7 * s, c.y + 1.8 * s), pos2(c.x + 4.7 * s, c.y + 1.8 * s)], needle_stroke);
        p.line_segment([pos2(c.x, c.y + 1.8 * s), pos2(c.x, c.y + 6.8 * s)], needle_stroke);
    }
}

#[allow(dead_code)]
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
    #[allow(dead_code)]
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
    // Mapa: explorador real embebido dentro de la cabecera del juego (reutiliza maps.rs).
    if app.game_tab == GameTab::Map {
        app.selected_map_game = game.id.clone();
        app.map_explorer = true;
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(panel)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.set_width(panel.width());
        crate::ui::maps::render_game_map(app, &mut child);
        return;
    }
    // Mejores momentos: vista completa de clips con Features (reutiliza clips.rs).
    if app.game_tab == GameTab::Clips {
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(panel)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.set_width(panel.width());
        crate::ui::clips::render(app, &mut child);
        return;
    }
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
            crox_core::i18n::tr(lang, "Sugerencias e ideas", "Suggestions & ideas").to_string(),
            crox_core::i18n::tr(lang, "¿Tienes una idea para este juego o para Crox? Cuéntanosla y explora las mejoras disponibles.", "Got an idea for this game or for Crox? Tell us and explore the available upgrades.").to_string(),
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
                        1 => { app.selected_map_game = game.id.clone(); app.map_explorer = true; app.game_tab = GameTab::Map; }
                        2 => app.game_tab = GameTab::Clips,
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


fn pop_divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 11.0), Sense::hover());
    ui.painter().line_segment(
        [pos2(rect.left() + 6.0, rect.center().y), pos2(rect.right() - 6.0, rect.center().y)],
        Stroke::new(1.0_f32, rgba(255, 255, 255, 22)),
    );
}

fn pop_caption(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    ui.painter().text(pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, text, fid(9.2, FONT_BOLD), rgba(255, 255, 255, 120));
}

fn pop_row(ui: &mut Ui, label: &str, right: &str, external: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect.shrink2(vec2(2.0, 1.0)), 8.0, rgba(255, 255, 255, 20));
    }
    let right_w = if right.is_empty() { 0.0 } else { p.layout_no_wrap(right.to_owned(), fid(9.6, FONT_BOLD), WHITE).size().x };
    let reserved = right_w + if external || !right.is_empty() { 28.0 } else { 0.0 };
    let g = truncated_galley(p, label, fid(12.4, FONT_BOLD), WHITE, (rect.width() - 20.0 - reserved).max(60.0));
    p.galley(pos2(rect.left() + 10.0, rect.center().y - g.size().y * 0.5), g, WHITE);
    let mut rx = rect.right() - 12.0;
    if external {
        p.text(pos2(rx, rect.center().y), Align2::RIGHT_CENTER, "↗", fid(12.0, FONT_BOLD), rgba(255, 255, 255, 190));
        rx -= 20.0;
    } else if !right.is_empty() {
        p.text(pos2(rx, rect.center().y), Align2::RIGHT_CENTER, "›", fid(14.0, FONT_BOLD), rgba(255, 255, 255, 150));
        rx -= 12.0;
    }
    if !right.is_empty() {
        p.text(pos2(rx, rect.center().y), Align2::RIGHT_CENTER, right, fid(9.6, FONT_BOLD), rgba(255, 255, 255, 190));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn pop_toggle(ui: &mut Ui, label: &str, on: &mut bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect.shrink2(vec2(2.0, 1.0)), 8.0, rgba(255, 255, 255, 20));
    }
    let sw = Rect::from_min_size(pos2(rect.right() - 50.0, rect.center().y - 10.0), vec2(38.0, 20.0));
    let g = truncated_galley(p, label, fid(12.2, FONT_BOLD), WHITE, (sw.left() - (rect.left() + 10.0) - 10.0).max(60.0));
    p.galley(pos2(rect.left() + 10.0, rect.center().y - g.size().y * 0.5), g, WHITE);
    p.rect_filled(sw, 10.0, if *on { YELLOW } else { rgba(255, 255, 255, 34) });
    let kx = if *on { sw.right() - 10.0 } else { sw.left() + 10.0 };
    p.circle_filled(pos2(kx, sw.center().y), 7.0, if *on { INK } else { WHITE });
    let clicked = resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
    if clicked { *on = !*on; }
    clicked
}

fn render_help_popover(app: &mut CroxApp, ctx: &egui::Context, lang: crox_core::model::Language, game_title: &str, anchor: Rect, close: &mut bool) {
    let title = game_title.to_uppercase();
    let shown = egui::Area::new(egui::Id::new("crox_gd_help_popover"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(anchor.left() - 2.0, anchor.bottom() + 6.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(48, 52, 58))
                .stroke(Stroke::new(1.0_f32, rgba(255, 255, 255, 28)))
                .corner_radius(14.0)
                .inner_margin(egui::Margin::symmetric(8, 8))
                .show(ui, |ui| {
                    ui.set_width(286.0);
                    ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                    pop_caption(ui, &title);
                    if pop_row(ui, crox_core::i18n::tr(lang, "Informar de un problema", "Report a problem"), "", false) {
                        *close = true;
                        app.notify(crox_core::i18n::tr(lang, "Gracias. Tu informe se ha registrado en la cola local.", "Thanks. Your report has been logged to the local queue."), false);
                    }
                    if pop_row(ui, crox_core::i18n::tr(lang, "Sugerir un mod", "Suggest a mod"), "", false) {
                        *close = true;
                        app.game_tab = GameTab::Tools;
                    }
                    pop_divider(ui);
                    pop_caption(ui, "GENERAL");
                    if pop_row(ui, crox_core::i18n::tr(lang, "Solicitud de función", "Feature request"), "", true) {
                        *close = true;
                        app.notify(crox_core::i18n::tr(lang, "Solicitud de función enviada.", "Feature request sent."), false);
                    }
                    if pop_row(ui, crox_core::i18n::tr(lang, "Enviar comentarios", "Send feedback"), "", true) {
                        *close = true;
                        app.notify(crox_core::i18n::tr(lang, "Comentarios enviados. ¡Gracias!", "Feedback sent. Thanks!"), false);
                    }
                });
        });
    let pop_rect = shown.response.rect;
    let inside = ctx.input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos())).map(|p| pop_rect.contains(p)).unwrap_or(false);
    ctx.memory_mut(|m| m.data.insert_temp(egui::Id::new("gd_pop_hover"), inside));
}

fn render_dots_popover(app: &mut CroxApp, ctx: &egui::Context, lang: crox_core::model::Language, game_id: &str, anchor: Rect, close: &mut bool, ui_id: egui::Id) {
    let _ = ui_id;
    let Some(game_snap) = app.state.find_game(game_id).cloned() else { return; };
    let mut off = game_snap.game_hotkeys_disabled;
    let mut hide = game_snap.hide_in_sidebar;
    let store_label = game_snap.store_badge();
    let compat_status = game_snap.effective_compat_status();
    let compat_badge = compat_status.label(lang);
    let presets_count = format!("{}", game_snap.presets.len());
    let launch_label = if game_snap.launch_args.trim().is_empty() { "—" } else { "CLI" };
    let mut dirty = false;
    let shown = egui::Area::new(egui::Id::new("crox_gd_dots_popover"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2((anchor.right() - 316.0).max(8.0), anchor.bottom() + 6.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(48, 52, 58))
                .stroke(Stroke::new(1.0_f32, rgba(255, 255, 255, 28)))
                .corner_radius(14.0)
                .inner_margin(egui::Margin::symmetric(8, 8))
                .show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                    if pop_row(ui, crox_core::i18n::tr(lang, "Fuente del juego", "Game source"), store_label, false) {
                        *close = true;
                        app.open_launch_options(game_id);
                    }
                    if pop_row(ui, crox_core::i18n::tr(lang, "Compatibilidad", "Compatibility"), compat_badge, false) {
                        *close = true;
                        app.show_changelog_modal = true;
                    }
                    if pop_row(ui, crox_core::i18n::tr(lang, "Registro de cambios", "Changelog"), "", false) {
                        *close = true;
                        app.show_changelog_modal = true;
                    }
                    if pop_row(ui, crox_core::i18n::tr(lang, "Presets de mods", "Mod presets"), &presets_count, false) {
                        *close = true;
                        app.open_presets(game_id);
                    }
                    if pop_row(ui, crox_core::i18n::tr(lang, "Opciones de lanzamiento", "Launch options"), launch_label, false) {
                        *close = true;
                        app.open_launch_options(game_id);
                    }
                    pop_divider(ui);
                    let mut auto_hl = app.state.settings.auto_highlights_enabled;
                    if pop_toggle(ui, crox_core::i18n::tr(lang, "Destacados automáticos", "Auto highlights"), &mut auto_hl) {
                        app.state.settings.auto_highlights_enabled = auto_hl;
                        dirty = true;
                    }
                    let mut ov = app.state.settings.overlay_enabled;
                    if pop_toggle(ui, crox_core::i18n::tr(lang, "Overlay", "Overlay"), &mut ov) {
                        app.state.settings.overlay_enabled = ov;
                        dirty = true;
                    }
                    pop_divider(ui);
                    let mut hk = app.state.settings.hotkeys_enabled;
                    if pop_toggle(ui, crox_core::i18n::tr(lang, "Mostrar atajos de teclado", "Show keyboard shortcuts"), &mut hk) {
                        app.state.settings.hotkeys_enabled = hk;
                        dirty = true;
                    }
                    if pop_toggle(ui, crox_core::i18n::tr(lang, "Desactivar atajos de teclado en este juego", "Disable shortcuts for this game"), &mut off) {
                        if let Some(g) = app.state.find_game_mut(game_id) { g.game_hotkeys_disabled = off; }
                        dirty = true;
                    }
                    if pop_row(ui, crox_core::i18n::tr(lang, "Restablecer todos los atajos", "Reset all shortcuts"), "", false) {
                        *close = true;
                        app.reset_game_hotkeys(game_id);
                    }
                    if pop_row(ui, crox_core::i18n::tr(lang, "Limpiar todos los atajos", "Clear all shortcuts"), "", false) {
                        *close = true;
                        app.clear_game_hotkeys(game_id);
                    }
                    if pop_row(ui, crox_core::i18n::tr(lang, "Crear acceso directo en el escritorio", "Create desktop shortcut"), "", false) {
                        *close = true;
                        app.notify(crox_core::i18n::tr(lang, "Acceso directo creado en el escritorio.", "Desktop shortcut created."), false);
                    }
                    if pop_toggle(ui, crox_core::i18n::tr(lang, "Ocultar en la barra lateral", "Hide from sidebar"), &mut hide) {
                        if let Some(g) = app.state.find_game_mut(game_id) { g.hide_in_sidebar = hide; }
                        dirty = true;
                    }
                    if pop_row(ui, crox_core::i18n::tr(lang, "Diagnóstico de entorno", "Environment diagnostics"), "", false) {
                        *close = true;
                        app.show_diagnostics_modal = true;
                    }
                    pop_divider(ui);
                    if pop_row(ui, crox_core::i18n::tr(lang, "Restablecer", "Reset"), "", false) {
                        *close = true;
                        app.state.settings.hotkeys_enabled = true;
                        app.state.settings.auto_highlights_enabled = true;
                        app.state.settings.overlay_enabled = true;
                        app.state.settings.save_mods_enabled = true;
                        if let Some(g) = app.state.find_game_mut(game_id) {
                            g.game_hotkeys_disabled = false;
                            g.hide_in_sidebar = false;
                        }
                        app.mark_dirty();
                        app.notify(crox_core::i18n::tr(lang, "Ajustes de la ficha restablecidos.", "Game page settings reset."), false);
                    }
                });
        });
    if dirty { app.mark_dirty(); }
    let pop_rect = shown.response.rect;
    let inside = ctx.input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos())).map(|p| pop_rect.contains(p)).unwrap_or(false);
    ctx.memory_mut(|m| m.data.insert_temp(egui::Id::new("gd_pop_hover"), inside));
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
    let content_x = cover.right() + 20.0;
    let title_max = (header_rect.right() - content_x - 4.0).max(60.0);
    let title_galley = truncated_galley(&painter, &game.title, fid(20.0, FONT_EXTRA), WHITE, title_max);
    painter.galley(pos2(content_x, hy + 8.0), title_galley, WHITE);

    let cy = hy + 66.0;
    let play_w = if full_w >= 380.0 { 124.0 } else { 104.0 };
    let play_rect = Rect::from_min_size(pos2(content_x, cy - 17.0), vec2(play_w, 34.0));
    let split_x = play_rect.left() + play_w - 38.0;
    let play_resp = ui.interact(Rect::from_min_max(play_rect.min, pos2(split_x, play_rect.bottom())), ui.id().with("gd_c_play"), Sense::click());
    let drop_rect = Rect::from_min_max(pos2(split_x, play_rect.top()), play_rect.max);
    let drop_resp = ui.interact(drop_rect, ui.id().with("gd_c_drop"), Sense::click());
    let btn_fill = if play_resp.hovered() || drop_resp.hovered() { Color32::from_rgb(231, 234, 239) } else { WHITE };
    painter.rect_filled(play_rect, 10.0, btn_fill);
    painter.line_segment([pos2(split_x, play_rect.top() + 8.0), pos2(split_x, play_rect.bottom() - 8.0)], Stroke::new(1.0_f32, rgba(20, 23, 28, 50)));
    let label = if is_session { crox_core::i18n::tr(lang, "Detener", "Stop") } else { crox_core::i18n::tr(lang, "Jugar", "Play") };
    draw_play(&painter, pos2(play_rect.left() + 17.0, cy), INK, 9.5);
    let c_play_g = truncated_galley(&painter, label, fid(13.4, FONT_BOLD), INK, (split_x - (play_rect.left() + 30.0) - 4.0).max(24.0));
    painter.galley(pos2(play_rect.left() + 30.0, cy - c_play_g.size().y * 0.5), c_play_g, INK);
    draw_chevron(&painter, pos2(split_x + 16.0, cy), true, INK, 4.0);

    let right = hx + full_w;
    let saved_w = if full_w >= 320.0 {
        112.0
    } else {
        (right - play_rect.right() - 8.0).clamp(86.0, 112.0)
    };
    let saved_rect = Rect::from_min_size(pos2(right - saved_w, cy - 16.0), vec2(saved_w, 32.0));
    let saved_resp = ui.interact(saved_rect, ui.id().with("gd_c_saved"), Sense::click());
    painter.rect_filled(saved_rect, 16.0, if saved_resp.hovered() { rgba(60, 64, 73, 170) } else { rgba(21, 24, 30, 140) });
    painter.rect_stroke(saved_rect, 16.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 22)), StrokeKind::Inside);
    let sw_r = Rect::from_center_size(pos2(saved_rect.left() + 18.0, cy), vec2(26.0, 15.0));
    let save_on = app.state.settings.save_mods_enabled;
    painter.rect_filled(sw_r, 8.0, if save_on { CYAN } else { rgba(255, 255, 255, 40) });
    painter.circle_filled(pos2(if save_on { sw_r.right() - 7.5 } else { sw_r.left() + 7.5 }, cy), 5.5, WHITE);
    let pro_badge = Rect::from_min_size(pos2(saved_rect.right() - 30.0, cy - 7.0), vec2(25.0, 14.0));
    let save_txt_max = (pro_badge.left() - (saved_rect.left() + 34.0) - 3.0).max(16.0);
    let save_g = truncated_galley(&painter, crox_core::i18n::tr(lang, "Guardar", "Save"), fid(9.6, FONT_BOLD), WHITE, save_txt_max);
    painter.galley(pos2(saved_rect.left() + 34.0, cy - save_g.size().y * 0.5), save_g, WHITE);
    let pro_a = Color32::from_rgb(78, 205, 232);
    let pro_b = Color32::from_rgb(196, 98, 226);
    mesh_rect(&painter, pro_badge, pro_a, pro_a, pro_b, pro_b);
    painter.text(pro_badge.center(), Align2::CENTER_CENTER, "PRO", fid(7.4, FONT_EXTRA), WHITE);
    if saved_resp.clicked() {
        app.state.settings.save_mods_enabled = !app.state.settings.save_mods_enabled;
        app.mark_dirty();
    }
    if saved_rect.left() - play_rect.right() >= 82.0 {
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
        draw_bell(&painter, bell_c, WHITE, game.followed);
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
    let mut close_clicked = false;
    let screen = ctx.screen_rect();
    let mut backdrop_clicked = false;
    egui::Area::new(egui::Id::new("crox_mod_info_scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .interactable(true)
        .show(ctx, |ui| {
            let (full, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(full, 0.0, rgba(8, 10, 14, 165));
            if resp.clicked() {
                backdrop_clicked = true;
            }
        });
    let card_w = (screen.width() - 40.0).clamp(300.0, 500.0);
    egui::Area::new(egui::Id::new("crox_mod_info_card"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .interactable(true)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(0x1f, 0x22, 0x28))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x4a, 0x51, 0x60)))
                .corner_radius(14.0)
                .inner_margin(egui::Margin::same(24))
                .show(ui, |ui| {
                    ui.set_min_width((card_w - 48.0).min(452.0));
                    ui.set_max_width(card_w - 48.0);
                    let inner_w = ui.available_width();
                    let name = if es { &m.name_es } else { &m.name_en };
                    // Custom modal header (opaque #1f2228 surface with zero default title-bar bleed).
                    ui.horizontal(|ui| {
                        let head_w = (inner_w - 40.0).max(120.0);
                        ui.allocate_ui_with_layout(
                            vec2(head_w, 0.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_max_width(head_w);
                            ui.label(
                                egui::RichText::new(tr(lang, "INFORMACIÓN DEL MOD", "MOD INFORMATION"))
                                    .font(fid(10.0, FONT_BOLD))
                                    .color(Color32::from_rgb(162, 170, 184)),
                            );
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                                draw_info(ui.painter(), ir.center(), YELLOW);
                                ui.add_space(4.0);
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(name)
                                            .font(fid(18.5, FONT_EXTRA))
                                            .color(WHITE),
                                    )
                                    .wrap(),
                                );
                            });
                            },
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            let (xr, xresp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                            let xp = ui.painter();
                            xp.rect_filled(
                                xr,
                                14.0,
                                if xresp.hovered() { rgba(255, 255, 255, 32) } else { rgba(255, 255, 255, 14) },
                            );
                            let xc = xr.center();
                            let xcol = if xresp.hovered() { WHITE } else { Color32::from_rgb(196, 202, 214) };
                            xp.line_segment([pos2(xc.x - 4.5, xc.y - 4.5), pos2(xc.x + 4.5, xc.y + 4.5)], Stroke::new(1.6_f32, xcol));
                            xp.line_segment([pos2(xc.x + 4.5, xc.y - 4.5), pos2(xc.x - 4.5, xc.y + 4.5)], Stroke::new(1.6_f32, xcol));
                            if xresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                close_clicked = true;
                            }
                        });
                    });
                    ui.add_space(10.0);
                    let (div, _) = ui.allocate_exact_size(vec2(inner_w, 1.0), Sense::hover());
                    ui.painter().line_segment([div.left_top(), div.right_top()], Stroke::new(1.0_f32, rgba(255, 255, 255, 22)));
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new(if es { "Qué hace" } else { "What it does" }).font(fid(11.2, FONT_BOLD)).color(YELLOW));
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(egui::RichText::new(mod_help_text(&m, lang)).font(fid(13.0, FONT_SEMI)).color(Color32::from_rgb(232, 236, 242))).wrap());
                    ui.add_space(14.0);
                    ui.label(egui::RichText::new(if es { "Configuración en Crox" } else { "Configuration in Crox" }).font(fid(11.2, FONT_BOLD)).color(YELLOW));
                    ui.add_space(6.0);
                    let cfg = match &m.kind {
                        ModKind::Toggle { enabled } => if *enabled { if es { "Tipo: interruptor · Estado: ON (aplicado y verificado)".to_string() } else { "Type: toggle · State: ON (applied and verified)".to_string() } } else if es { "Tipo: interruptor · Estado: OFF".to_string() } else { "Type: toggle · State: OFF".to_string() },
                        ModKind::Numeric { value, min, max, step, unit } => format!("{}: {} · {} {}–{} · {} {}", if es { "Tipo: deslizador" } else { "Type: slider" }, numeric_label(*value, *step, unit), if es { "Rango" } else { "Range" }, numeric_label(*min, *step, unit), numeric_label(*max, *step, unit), if es { "Paso" } else { "Step" }, numeric_label(*step, *step, "")),
                        ModKind::Action { count, .. } => format!("{} · {} {}", if es { "Tipo: acción repetible · Usos" } else { "Type: repeatable action · Uses" }, count, if es { "(sin efecto en memoria)" } else { "(no memory effect)" }),
                    };
                    let hk = if m.hotkey.trim().is_empty() || m.hotkey.trim() == "—" { if es { "Sin atajo asignado" } else { "No shortcut assigned" } } else { &m.hotkey };
                    let engine = if supported { if es { "Parche/hook verificado para esta versión: Crox puede aplicarlo con el motor real." } else { "Verified patch/hook for this build: Crox can apply it with the real engine." } } else if es { "Sin parche verificado para esta versión: Crox lo rechaza honestamente y permanece OFF." } else { "No verified patch for this build: Crox refuses it and keeps it OFF." };
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x17, 0x1a, 0x1f))
                        .stroke(Stroke::new(1.0_f32, rgba(255, 255, 255, 18)))
                        .corner_radius(10.0)
                        .inner_margin(egui::Margin::symmetric(14, 12))
                        .show(ui, |ui| {
                            ui.set_width((inner_w - 28.0).max(160.0));
                            for (idx, line) in [cfg, format!("{}: {}", if es { "Atajo" } else { "Shortcut" }, hk), format!("{}: {}", if es { "Motor" } else { "Engine" }, engine)].into_iter().enumerate() {
                                ui.add(egui::Label::new(egui::RichText::new(format!("• {line}")).font(fid(12.3, FONT_SEMI)).color(Color32::from_rgb(214, 220, 232))).wrap());
                                if idx < 2 { ui.add_space(4.0); }
                            }
                        });
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        let btn = egui::Button::new(
                            egui::RichText::new(tr(lang, "Cerrar", "Close"))
                                .font(fid(12.5, FONT_BOLD))
                                .color(WHITE),
                        )
                        .fill(Color32::from_rgb(58, 64, 77))
                        .stroke(Stroke::new(1.0_f32, rgba(255, 255, 255, 26)))
                        .corner_radius(8.0)
                        .min_size(vec2(92.0, 32.0));
                        if ui.add(btn).clicked() {
                            close_clicked = true;
                        }
                        ui.add_space(10.0);
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(if es { "Información basada en los datos reales del trainer y el motor de Crox." } else { "Information reflects the real trainer data and Crox engine." })
                                    .font(fid(10.8, FONT_SEMI))
                                    .color(Color32::from_rgb(165, 173, 186)),
                            )
                            .wrap(),
                        );
                    });
                });
        });
    if close_clicked || backdrop_clicked || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { app.mod_info_id = None; }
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
    let accent = Color32::from_rgb(game.accent_rgb[0], game.accent_rgb[1], game.accent_rgb[2]);
    if total_mods == 0 {
        render_without_mods(app, ui, &game, game_id, lang, accent);
        return;
    }

    const LEFT_MARGIN: f32 = 22.0;
    const RIGHT_MARGIN: f32 = 30.0;
    const TOP_MARGIN: f32 = 14.0;
    const GAP: f32 = 28.0;
    let raw_avail = (ui.available_width() - LEFT_MARGIN - RIGHT_MARGIN).max(0.0);
    let compact_page = raw_avail < 760.0;
    let avail_w = raw_avail.max(640.0);
    let right_w = 400.0_f32.min((avail_w * 0.37).max(300.0));
    let left_w = (avail_w - right_w - GAP).max(360.0);

    egui::Frame::new()
        .fill(Color32::TRANSPARENT)
        .inner_margin(egui::Margin {
            left: LEFT_MARGIN as i8,
            right: RIGHT_MARGIN as i8,
            top: TOP_MARGIN as i8,
            bottom: 0,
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
            let cover = Rect::from_min_size(pos2(hx + 3.0, hy + 16.0), vec2(58.0, 80.0));
            painter.rect_filled(cover, 8.0, rgba(30, 34, 42, 235));
            let portrait = game.steam_app_id.and_then(|a| app.art.cover(a));
            if let Some(tid) = portrait {
                egui::Image::new(egui::load::SizedTexture::new(tid, cover.size()))
                    .fit_to_exact_size(cover.size())
                    .corner_radius(8)
                    .paint_at(ui, cover);
            } else if let Some(tid) = game.steam_app_id.and_then(|a| app.art.icon(a).or_else(|| app.art.row(a))).or_else(|| app.art.row(0)) {
                // Without a portrait asset keep the square tile undistorted inside the 56×80 well.
                let sq = Rect::from_center_size(cover.center(), vec2(58.0, 58.0));
                egui::Image::new(egui::load::SizedTexture::new(tid, sq.size()))
                    .fit_to_exact_size(sq.size())
                    .corner_radius(8)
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
            let content_x = cover.right() + 20.0;
            let title_max = (header_rect.right() - content_x - 16.0).max(80.0);
            let title_galley = truncated_galley(&painter, &game.title, fid(26.0, FONT_BOLD), WHITE, title_max);
            let title_w = title_galley.size().x;
            painter.galley(pos2(content_x, hy + 12.0), title_galley, WHITE);
            let (compat_col, compat_txt) = crate::ui::game_tools::compat_visuals(game.effective_compat_status(), lang);
            let pill_x = content_x + title_w + 12.0;
            let pill_g = painter.layout_no_wrap(compat_txt.to_owned(), fid(10.2, FONT_BOLD), compat_col);
            let pill_w = pill_g.size().x + 18.0;
            if pill_x + pill_w <= header_rect.right() - 8.0 {
                let pill_r = Rect::from_min_size(pos2(pill_x, hy + 18.0), vec2(pill_w, 22.0));
                let pill_resp = ui.interact(pill_r, ui.id().with("gd_compat_pill"), Sense::click());
                painter.rect_filled(pill_r, 11.0, rgba(16, 18, 24, if pill_resp.hovered() { 230 } else { 190 }));
                painter.rect_stroke(pill_r, 11.0, Stroke::new(1.0_f32, compat_col), StrokeKind::Inside);
                painter.galley(pos2(pill_r.left() + 9.0, pill_r.center().y - pill_g.size().y * 0.5), pill_g, compat_col);
                if pill_resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(crox_core::i18n::tr(lang, "Ver compatibilidad y registro de cambios", "View compatibility and changelog")).clicked() {
                    app.show_changelog_modal = true;
                }
            }

            let ctrl_y = hy + 79.0;
            // Jugar + chevron unidos visualmente en una sola cápsula (como Wand).
            let play_left = Rect::from_min_size(pos2(content_x, ctrl_y - 20.0), vec2(118.0, 40.0));
            let play_right = Rect::from_min_size(pos2(play_left.right() - 12.0, ctrl_y - 20.0), vec2(48.0, 40.0));
            let play_rect = Rect::from_min_max(play_left.min, play_right.max);
            let play_hit = Rect::from_min_max(play_left.min, pos2(play_left.right() - 6.0, play_left.max.y));
            let drop_hit = Rect::from_min_max(pos2(play_left.right() - 6.0, play_left.min.y), play_right.max);
            let play_resp = ui.interact(play_hit, ui.id().with("gd_play"), Sense::click());
            let drop_resp = ui.interact(drop_hit, ui.id().with("gd_play_drop"), Sense::click());
            let btn_fill = if play_resp.hovered() || drop_resp.hovered() {
                Color32::from_rgb(231, 234, 239)
            } else {
                WHITE
            };
            painter.rect_filled(play_right, 20.0, if drop_resp.hovered() { rgba(112, 116, 124, 240) } else { rgba(88, 92, 100, 232) });
            painter.rect_filled(play_left, 20.0, btn_fill);
            let play_label = if is_session {
                crox_core::i18n::tr(lang, "Detener", "Stop")
            } else {
                crox_core::i18n::tr(lang, "Jugar", "Play")
            };
            draw_play(&painter, pos2(play_left.left() + 22.0, play_left.center().y), INK, 10.5);
            let play_g = truncated_galley(&painter, play_label, fid(14.0, FONT_BOLD), INK, (play_left.width() - 48.0).max(24.0));
            painter.galley(pos2(play_left.left() + 38.0, play_left.center().y - play_g.size().y * 0.5), play_g, INK);
            // Sin línea entre el botón y el desplegable: en Wand el círculo gris queda parcialmente detrás del botón blanco.
            draw_chevron(&painter, pos2(play_left.right() + 18.0, play_rect.center().y), true, WHITE, 4.0);

            let right = header_rect.right();
            let hdr_gap = 9.0_f32;
            let hdr_font = fid(12.6, FONT_BOLD);
            let pro_txt = crox_core::i18n::tr(lang, "Mods guardados", "Saved mods");
            let help_txt = crox_core::i18n::tr(lang, "Ayuda", "Help");
            let help_natural_w = painter.layout_no_wrap(help_txt.to_owned(), hdr_font.clone(), WHITE).size().x;
            let pro_natural_w = painter.layout_no_wrap(pro_txt.to_owned(), hdr_font.clone(), WHITE).size().x;
            let dots_w = 40.0_f32;
            let fav_w = 82.0_f32;
            let help_w = (36.0 + help_natural_w + 18.0).max(94.0);
            let desired_pro_w = (45.0 + pro_natural_w + 10.0 + 28.0 + 12.0).max(188.0);
            let avail_right = (right - (play_rect.right() + 12.0)).max(240.0);
            let fixed_others = dots_w + help_w + fav_w + hdr_gap * 3.0;
            let pro_w = desired_pro_w.min((avail_right - fixed_others).max(112.0));
            let dots_rect = Rect::from_min_size(pos2(right - dots_w, ctrl_y - 20.0), vec2(dots_w, 40.0));
            let dots_c = dots_rect.center();
            let help_rect = Rect::from_min_size(pos2(dots_rect.left() - hdr_gap - help_w, ctrl_y - 20.0), vec2(help_w, 40.0));
            let pro_rect = Rect::from_min_size(pos2(help_rect.left() - hdr_gap - pro_w, ctrl_y - 20.0), vec2(pro_w, 40.0));
            let fav_rect = Rect::from_min_size(pos2(pro_rect.left() - hdr_gap - fav_w, ctrl_y - 20.0), vec2(fav_w, 40.0));
            let star_c = pos2(fav_rect.left() + 21.0, ctrl_y);
            let bell_c = pos2(fav_rect.left() + 61.0, ctrl_y);
            let star_rect = Rect::from_min_max(fav_rect.min, pos2(fav_rect.center().x, fav_rect.max.y));
            let bell_rect = Rect::from_min_max(pos2(fav_rect.center().x, fav_rect.min.y), fav_rect.max);
            let star_resp = ui.interact(star_rect, ui.id().with("gd_star"), Sense::click());
            let bell_resp = ui.interact(bell_rect, ui.id().with("gd_bell"), Sense::click());
            let pro_resp = ui.interact(pro_rect, ui.id().with("gd_pro"), Sense::click());
            let help_resp = ui.interact(help_rect, ui.id().with("gd_help"), Sense::click());
            let dots_resp = ui.interact(dots_rect, ui.id().with("gd_dots"), Sense::click());

            painter.rect_filled(fav_rect, 20.0, if star_resp.hovered() || bell_resp.hovered() { rgba(255, 255, 255, 46) } else { rgba(255, 255, 255, 25) });
            painter.line_segment([pos2(fav_rect.center().x, ctrl_y - 9.0), pos2(fav_rect.center().x, ctrl_y + 9.0)], Stroke::new(1.0_f32, rgba(255, 255, 255, 26)));
            painter.rect_filled(help_rect, 20.0, if help_resp.hovered() { rgba(255, 255, 255, 46) } else { rgba(255, 255, 255, 25) });
            painter.rect_filled(dots_rect, 20.0, if dots_resp.hovered() { rgba(255, 255, 255, 46) } else { rgba(255, 255, 255, 25) });
            draw_star(&painter, star_c, 7.6, if game.favorite { YELLOW } else { WHITE }, game.favorite);
            draw_bell(&painter, bell_c, WHITE, game.followed);
            // Mods guardados pill
            painter.rect_filled(pro_rect, 20.0, if pro_resp.hovered() { rgba(255, 255, 255, 46) } else { rgba(255, 255, 255, 25) });
            let sw_r = Rect::from_center_size(pos2(pro_rect.left() + 24.0, ctrl_y), vec2(28.0, 16.0));
            let save_on = app.state.settings.save_mods_enabled;
            painter.rect_filled(sw_r, 8.0, if save_on { CYAN } else { rgba(255, 255, 255, 40) });
            let knob_x = if save_on { sw_r.right() - 8.0 } else { sw_r.left() + 8.0 };
            painter.circle_filled(pos2(knob_x, sw_r.center().y), 6.0, WHITE);
            let pro_badge = Rect::from_min_size(pos2(pro_rect.right() - 40.0, ctrl_y - 7.5), vec2(28.0, 15.0));
            let pro_txt_max = (pro_badge.left() - (pro_rect.left() + 45.0) - 8.0).max(20.0);
            let pro_g = truncated_galley(&painter, pro_txt, hdr_font.clone(), WHITE, pro_txt_max);
            painter.galley(pos2(pro_rect.left() + 45.0, ctrl_y - pro_g.size().y * 0.5), pro_g, WHITE);
            let pro_a = Color32::from_rgb(78, 205, 232);
            let pro_b = Color32::from_rgb(196, 98, 226);
            mesh_rect(&painter, pro_badge, pro_a, pro_a, pro_b, pro_b);
            painter.text(pro_badge.center(), Align2::CENTER_CENTER, "PRO", fid(8.2, FONT_EXTRA), WHITE);
            // Help pill
            painter.circle_stroke(pos2(help_rect.left() + 22.0, ctrl_y), 6.4, Stroke::new(1.6_f32, WHITE));
            painter.text(pos2(help_rect.left() + 22.0, ctrl_y - 0.5), Align2::CENTER_CENTER, "?", fid(10.0, FONT_BOLD), WHITE);
            let help_txt_max = (help_rect.right() - (help_rect.left() + 36.0) - 10.0).max(24.0);
            let help_g = truncated_galley(&painter, help_txt, hdr_font, WHITE, help_txt_max);
            painter.galley(pos2(help_rect.left() + 36.0, ctrl_y - help_g.size().y * 0.5), help_g, WHITE);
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
            let help_key = ui.id().with("gd_help_open");
            let dots_key = ui.id().with("gd_dots_open");
            let mut help_open = ui.memory(|m| m.data.get_temp::<bool>(help_key).unwrap_or(false));
            let mut dots_open = ui.memory(|m| m.data.get_temp::<bool>(dots_key).unwrap_or(false));
            if help_resp.clicked() {
                help_open = !help_open;
                dots_open = false;
            }
            if dots_resp.clicked() {
                dots_open = !dots_open;
                help_open = false;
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
            if help_open {
                let mut close = false;
                render_help_popover(app, &ctx, lang, &game.title, help_rect, &mut close);
                if close { help_open = false; }
            }
            if dots_open {
                let mut close = false;
                render_dots_popover(app, &ctx, lang, &game.id, dots_rect, &mut close, ui.id());
                if close { dots_open = false; }
            }
            if help_open || dots_open {
                if ctx.input(|i| i.pointer.any_click()) {
                    let ptr = ctx.input(|i| i.pointer.interact_pos());
                    let inside = ptr.map(|p| help_rect.contains(p) || dots_rect.contains(p)).unwrap_or(false);
                    let in_popup = ctx.memory(|m| m.data.get_temp::<bool>(egui::Id::new("gd_pop_hover")).unwrap_or(false));
                    if !inside && !in_popup {
                        help_open = false;
                        dots_open = false;
                    }
                }
                if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    help_open = false;
                    dots_open = false;
                }
            }
            ui.memory_mut(|m| {
                m.data.insert_temp(help_key, help_open);
                m.data.insert_temp(dots_key, dots_open);
            });

            ui.add_space(5.0);

            if app.game_tab != GameTab::Customize {
                let panel_h = if matches!(app.game_tab, GameTab::Map | GameTab::Clips) {
                    (ui.available_height() - 4.0).clamp(520.0, 900.0)
                } else {
                    (ui.available_height() - 4.0).clamp(340.0, 640.0)
                };
                let (panel_rect, _) = ui.allocate_exact_size(vec2(full_w, panel_h), Sense::hover());
                render_context_tab(app, &mut *ui, &game, panel_rect);
                render_play_menu(app, &mut *ui, &game, game_id, play_rect, menu_open, is_session, menu_id);
                return;
            }

            // ───────────────────────── Toolbar ─────────────────────────
            let (tb_rect, _) = ui.allocate_exact_size(vec2(full_w, 32.0), Sense::hover());
            let chip_rect = Rect::from_min_size(tb_rect.min, vec2(80.0, 32.0));
            let chip_resp = ui.interact(chip_rect, ui.id().with("gd_chip_all"), Sense::click());
            painter.rect_filled(chip_rect, 16.0, if chip_resp.hovered() { Color32::from_rgb(228, 232, 238) } else { WHITE });
            draw_grid_icon(&painter, Rect::from_center_size(pos2(chip_rect.left() + 20.0, chip_rect.center().y), vec2(15.0, 15.0)), INK);
            painter.text(pos2(chip_rect.left() + 34.0, chip_rect.center().y), Align2::LEFT_CENTER, "Todos", fid(12.8, FONT_BOLD), INK);
            if chip_resp.clicked() {
                app.selected_category = None;
                app.pinned_only = false;
                app.game_mod_search.clear();
            }
            let search_w = 254.0_f32.min((full_w * 0.42).max(220.0));
            // Buscador y filtro alineados a la derecha de la columna central, como Wand.
            let filter_rect = Rect::from_min_size(pos2(tb_rect.left() + left_w - 32.0, tb_rect.top()), vec2(32.0, 32.0));
            let search_rect = Rect::from_min_size(pos2(filter_rect.left() - 10.0 - search_w, tb_rect.top()), vec2(search_w, 32.0));
            painter.rect_filled(search_rect, 16.0, rgba(16, 18, 24, 152));
            painter.rect_stroke(search_rect, 16.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 34)), StrokeKind::Inside);
            draw_magnifier(&painter, pos2(search_rect.left() + 17.0, search_rect.center().y), rgba(255, 255, 255, 215));
            let filter_resp = ui.interact(filter_rect, ui.id().with("gd_filter"), Sense::click());
            painter.rect_filled(filter_rect, 16.0, if app.pinned_only { WHITE } else if filter_resp.hovered() { rgba(34, 38, 46, 196) } else { rgba(16, 18, 24, 152) });
            if !app.pinned_only { painter.rect_stroke(filter_rect, 16.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 34)), StrokeKind::Inside); }
            draw_filter_icon(&painter, filter_rect, if app.pinned_only { INK } else { WHITE });
            if filter_resp.clicked() {
                app.pinned_only = !app.pinned_only;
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

            ui.add_space(18.0);

            // ───────────────────────── Filter mods ─────────────────────────
            let query = app.game_mod_search.trim().to_lowercase();
            let matches_query = |m: &ModEntry| {
                query.is_empty()
                    || m.name_es.to_lowercase().contains(&query)
                    || m.name_en.to_lowercase().contains(&query)
                    || m.description_es.to_lowercase().contains(&query)
                    || m.description_en.to_lowercase().contains(&query)
            };
            // Cada grupo: None = Fijados (como Wand, los fijados también permanecen en su categoría).
            let mut groups: Vec<(Option<ModCategory>, Vec<ModEntry>)> = Vec::new();
            let pinned_items: Vec<ModEntry> = game
                .mods
                .iter()
                .filter(|m| m.pinned && matches_query(m))
                .cloned()
                .collect();
            if !pinned_items.is_empty() {
                groups.push((None, pinned_items));
            }
            for cat in ModCategory::ALL {
                let items: Vec<ModEntry> = game
                    .mods
                    .iter()
                    .filter(|m| m.category == cat && (!app.pinned_only || m.pinned) && matches_query(m))
                    .cloned()
                    .collect();
                if !items.is_empty() { groups.push((Some(cat), items)); }
            }
            let collapsed_key = ui.id().with("gd_collapsed_groups");
            let mut collapsed: HashSet<String> = ui
                .memory(|m| m.data.get_temp(collapsed_key).unwrap_or_default());
            let mut mods_h = 6.0_f32;
            for (cat, items) in &groups {
                let key = cat.map(|c| format!("{:?}", c)).unwrap_or_else(|| "pinned".to_string());
                mods_h += 42.0;
                if !collapsed.contains(&key) { mods_h += items.len() as f32 * 44.0; }
                mods_h += 18.0;
            }
            if groups.is_empty() { mods_h = 128.0; }
            let view_h = ui.available_height().max(520.0);
            // Debajo de los grupos van las tarjetas Vídeo / Sugerir / créditos (columna central).
            let cards_h = if app.state.settings.save_mods_enabled { 397.0_f32 } else { 443.0_f32 };
            let cols_h = (mods_h + cards_h).max(view_h);

            let (cols_rect, _) = ui.allocate_exact_size(vec2(full_w, cols_h), Sense::hover());
            let left_rect = Rect::from_min_size(cols_rect.min, vec2(left_w, cols_h));
            // Rail de Wand: ocupa la ventana; su pie PRO queda visible abajo aunque la lista siga bajando.
            let right_rect = Rect::from_min_size(pos2(cols_rect.left() + left_w + GAP, cols_rect.top() - 5.0), vec2(right_w, view_h + 5.0));

            // Fondo sólido de Wand bajo la zona de paneles; el arte solo queda en la cabecera.
            let screen_r = ui.max_rect();
            let dim_rect = Rect::from_min_max(pos2(screen_r.left(), cols_rect.top()), screen_r.max);
            painter.rect_filled(dim_rect, 0.0, Color32::from_rgb(29, 32, 37));

            // ───────────────────────── Left: mods panel ─────────────────────────
            let mut le = ui.new_child(
                UiBuilder::new()
                    .max_rect(left_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let lp = le.painter().clone();
            lp.rect_filled(Rect::from_min_size(left_rect.min, vec2(left_rect.width(), mods_h)), 10.0, Color32::from_rgb(33, 35, 40));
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
            let mut y = left_rect.top() + 6.0;
            let active_capture = app.capturing_hotkey.clone();
            for (group_cat, items) in &groups {
                let cat_key = group_cat.map(|c| format!("{:?}", c)).unwrap_or_else(|| "pinned".to_string());
                let is_collapsed = collapsed.contains(&cat_key);
                let header_rect = Rect::from_min_size(pos2(left_rect.left(), y), vec2(left_rect.width(), 42.0));
                let h_resp = le.interact(header_rect, le.id().with(("gd_group", cat_key.clone())), Sense::click());
                if h_resp.hovered() {
                    lp.rect_filled(Rect::from_min_size(header_rect.min + vec2(6.0, 2.0), vec2(header_rect.width() - 12.0, 38.0)), 8.0, rgba(255, 255, 255, 8));
                }
                let hcy = header_rect.center().y;
                if let Some(cat) = group_cat {
                    draw_cat_icon(&lp, pos2(left_rect.left() + 24.0, hcy), *cat, WHITE);
                } else {
                    // Pin icon for the "Fijados" header.
                    let pr = Rect::from_center_size(pos2(left_rect.left() + 24.0, hcy), vec2(15.0, 17.0));
                    draw_pin(&lp, pr, WHITE, true);
                }
                let cat_label = group_cat.map(|c| c.label(lang)).unwrap_or_else(|| crox_core::i18n::tr(lang, "Fijados", "Pinned"));
                lp.text(pos2(left_rect.left() + 43.0, hcy), Align2::LEFT_CENTER, cat_label, fid(13.8, FONT_BOLD), WHITE);
                // Doble chevron vertical (estilo Wand) en los encabezados de grupo.
                let chev_col = if is_collapsed { rgba(255, 255, 255, 90) } else { rgba(255, 255, 255, 140) };
                draw_chevron(&lp, pos2(header_rect.right() - 22.0, hcy - 3.2), false, chev_col, 3.2);
                draw_chevron(&lp, pos2(header_rect.right() - 22.0, hcy + 3.2), true, chev_col, 3.2);
                if h_resp.clicked() {
                    if is_collapsed { collapsed.remove(&cat_key); } else { collapsed.insert(cat_key.clone()); }
                }
                y += 42.0;
                if !is_collapsed {
                    for m in items {
                        let row_rect = Rect::from_min_size(pos2(left_rect.left(), y), vec2(left_rect.width(), 44.0));
                        let row_resp = le.interact(row_rect, le.id().with(("gd_row", m.id.clone(), cat_key.clone())), Sense::hover());
                        if row_resp.hovered() {
                            lp.rect_filled(Rect::from_min_size(row_rect.min + vec2(4.0, 1.0), vec2(row_rect.width() - 8.0, 42.0)), 8.0, rgba(255, 255, 255, 9));
                        }
                        let cy = row_rect.center().y;
                        let right = row_rect.right();
                        let locked = !app.state.settings.save_mods_enabled;
                        // Wand no muestra papelera en las filas de mods; solo bolt (o candado si está bloqueado) y alfiler.
                        if locked {
                            draw_lock(&lp, pos2(row_rect.left() + 19.0, cy), rgba(255, 255, 255, 140), false);
                        } else {
                            draw_bolt(&lp, pos2(row_rect.left() + 17.0, cy), rgba(255, 255, 255, 128));
                        }
                        let pin_c = pos2(right - 30.0, cy);
                        let pin_rect = Rect::from_center_size(pin_c, vec2(22.0, 26.0));
                        let pin_resp = le.interact(pin_rect, le.id().with(("gd_pin", m.id.clone(), cat_key.clone())), Sense::click());
                        // Alfiler vertical: relleno cuando el mod está fijado, contorno cuando no.
                        let pin_col = if m.pinned {
                            Color32::from_rgb(0xff, 0xff, 0xff)
                        } else if pin_resp.hovered() {
                            Color32::from_rgb(0xd0, 0xd5, 0xdd)
                        } else {
                            Color32::from_rgb(0x8e, 0x94, 0xa0)
                        };
                        draw_pin(&lp, Rect::from_center_size(pin_c, vec2(15.0, 16.0)), pin_col, m.pinned);
                        if pin_resp.clicked() { actions.push(ModAction::Pin(m.id.clone())); }
                        // Calcular la píldora de atajo primero para evitar solapamientos con controles numéricos.
                        let hk_txt = if active_capture.as_ref().map(|(gid, mid)| gid == game_id && mid == &m.id).unwrap_or(false) {
                            crox_core::i18n::tr(lang, "Pulsa tecla…", "Press key…").to_string()
                        } else {
                            m.hotkey.clone()
                        };
                        let is_capturing = hk_txt.starts_with("Pulsa") || hk_txt.starts_with("Press");
                        // Atajos duales (p.ej. ↑/↓) apilados en dos píldoras.
                        let dual_parts: Vec<String> = if !is_capturing && hk_txt.contains('/') {
                            hk_txt.split('/').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).take(2).collect()
                        } else {
                            Vec::new()
                        };
                        let hk_chars = hk_txt.chars().count();
                        let hk_w = if hk_chars <= 2 && !is_capturing { 36.0 } else if hk_chars <= 9 { 70.0 } else { 94.0 };
                        let hk_col_w = if dual_parts.is_empty() {
                            hk_w
                        } else {
                            dual_parts.iter().map(|p| { let n = p.chars().count(); if n <= 2 { 36.0 } else if n <= 9 { 70.0 } else { 94.0 } }).fold(36.0_f32, f32::max)
                        };
                        let hk_center_x = right - 264.0;
                        let hotkey_left = hk_center_x - hk_col_w * 0.5;
                        let hotkey_rect = if !dual_parts.is_empty() {
                            Rect::from_center_size(pos2(hk_center_x, cy), vec2(hk_col_w.max(36.0), 44.0))
                        } else if hk_chars <= 9 {
                            Rect::from_center_size(pos2(hk_center_x, cy), vec2(hk_w, 26.0))
                        } else {
                            Rect::from_min_size(pos2(right - 299.0, cy - 13.0), vec2(hk_w, 26.0))
                        };
                        let seg_x = right - 400.0;
                        let num_x = (hotkey_left - 12.0 - 108.0).min(seg_x);
                        let ctrl_left = if matches!(m.kind, ModKind::Numeric { .. }) { num_x } else { seg_x };
                        // Nombre del mod: hasta 2 líneas (Wand no trunca a una sola).
                        let name = if lang == crox_core::model::Language::Es { &m.name_es } else { &m.name_en };
                        let name_max = (ctrl_left - (row_rect.left() + 37.0) - 24.0).max(80.0);
                        let name_col = if locked { rgba(255, 255, 255, 150) } else { WHITE };
                        let mut name_job = egui::text::LayoutJob::simple(name.clone(), fid(13.4, FONT_BOLD), name_col, name_max);
                        name_job.wrap = egui::text::TextWrapping { max_width: name_max, max_rows: 2, break_anywhere: false, overflow_character: Some('…') };
                        let name_galley = lp.layout_job(name_job);
                        let name_size = name_galley.size();
                        let name_pos = pos2(row_rect.left() + 37.0, cy - name_size.y * 0.5);
                        lp.galley(name_pos, name_galley.clone(), name_col);
                        // El punto amarillo de ayuda aparece solo en mods que traen explicación (como Wand).
                        if m.tier == 'A' && (!m.description_es.is_empty() || !m.description_en.is_empty()) {
                            let last_w = name_galley.rows.last().map(|r| r.rect.width()).unwrap_or(name_size.x);
                            let info_x = (name_pos.x + last_w + 11.0).min(ctrl_left - 10.0);
                            let info_y = if name_galley.rows.len() > 1 {
                                name_pos.y + name_galley.rows.last().map(|r| r.rect.center().y).unwrap_or(name_size.y).max(0.0)
                            } else {
                                cy
                            };
                            let info_c = pos2(info_x, info_y);
                            let info_rect = Rect::from_center_size(info_c, vec2(20.0, 20.0));
                            let info_resp = le.interact(info_rect, le.id().with(("gd_info", m.id.clone(), cat_key.clone())), Sense::click());
                            draw_info(&lp, info_c, if info_resp.hovered() { rgba(255, 255, 130, 255) } else { YELLOW });
                            let info_resp = info_resp.on_hover_text(crox_core::i18n::tr(lang, "Qué hace y cómo está configurado (clic para ver)", "What it does and how it is configured (click to view)"));
                            if info_resp.clicked() { actions.push(ModAction::Info(m.id.clone())); }
                        }
                        if locked {
                            row_resp.on_hover_text(crox_core::i18n::tr(lang, "Pulsa “Jugar” arriba para comenzar", "Press “Play” above to get started"));
                        }
                        // Controles: misma columna que en Wand (interruptor, atajo, alfiler).
                        match &m.kind {
                            ModKind::Toggle { enabled } => {
                                let tr = Rect::from_min_size(pos2(seg_x, cy - 12.0), vec2(64.0, 24.0));
                                lp.rect_filled(tr, 12.0, rgba(14, 16, 21, 112));
                                let off_rect = Rect::from_min_max(tr.min, pos2(tr.center().x, tr.max.y));
                                let on_rect = Rect::from_min_max(pos2(tr.center().x, tr.min.y), tr.max);
                                let off_resp = le.interact(off_rect, le.id().with(("gd_off", m.id.clone(), cat_key.clone())), Sense::click());
                                let on_resp = le.interact(on_rect, le.id().with(("gd_on", m.id.clone(), cat_key.clone())), Sense::click());
                                if *enabled {
                                    lp.rect_filled(on_rect, 12.0, CYAN);
                                    lp.text(off_rect.center(), Align2::CENTER_CENTER, "OFF", fid(9.8, FONT_BOLD), rgba(255, 255, 255, 110));
                                    lp.text(on_rect.center(), Align2::CENTER_CENTER, "ON", fid(9.8, FONT_BOLD), INK);
                                } else {
                                    // Toggle inactivo atenuado (estilo Wand): OFF en gris apagado.
                                    lp.rect_filled(tr, 12.0, rgba(14, 16, 21, 86));
                                    lp.rect_filled(off_rect, 12.0, if off_resp.hovered() { rgba(86, 90, 100, 190) } else { rgba(70, 74, 84, 170) });
                                    lp.text(off_rect.center(), Align2::CENTER_CENTER, "OFF", fid(9.8, FONT_BOLD), rgba(255, 255, 255, 155));
                                    lp.text(on_rect.center(), Align2::CENTER_CENTER, "ON", fid(9.8, FONT_BOLD), rgba(255, 255, 255, 70));
                                }
                                if off_resp.clicked() && *enabled { actions.push(ModAction::Toggle(m.id.clone(), false)); }
                                if on_resp.clicked() && !*enabled { actions.push(ModAction::Toggle(m.id.clone(), true)); }
                            }
                            ModKind::Numeric { value, min, max, step, unit } => {
                                // Stepper arriba + deslizador (slider) debajo cuando el mod es de rango.
                                let minus = Rect::from_center_size(pos2(num_x + 10.0, cy - 7.0), vec2(20.0, 24.0));
                                let val_rect = Rect::from_center_size(pos2(num_x + 54.0, cy - 7.0), vec2(48.0, 24.0));
                                let plus = Rect::from_center_size(pos2(num_x + 98.0, cy - 7.0), vec2(20.0, 24.0));
                                let m_resp = le.interact(minus, le.id().with(("gd_minus", m.id.clone(), cat_key.clone())), Sense::click());
                                let p_resp = le.interact(plus, le.id().with(("gd_plus", m.id.clone(), cat_key.clone())), Sense::click());
                                lp.rect_filled(minus, 8.0, if m_resp.hovered() { rgba(255, 255, 255, 38) } else { rgba(14, 16, 21, 140) });
                                lp.rect_filled(plus, 8.0, if p_resp.hovered() { rgba(255, 255, 255, 38) } else { rgba(14, 16, 21, 140) });
                                lp.text(minus.center(), Align2::CENTER_CENTER, "−", fid(12.0, FONT_BOLD), WHITE);
                                lp.text(plus.center(), Align2::CENTER_CENTER, "+", fid(12.0, FONT_BOLD), WHITE);
                                lp.rect_filled(val_rect, 8.0, rgba(14, 16, 21, 160));
                                let val_txt = numeric_label(*value, *step, unit);
                                lp.text(val_rect.center(), Align2::CENTER_CENTER, val_txt, fid(11.2, FONT_BOLD), WHITE);
                                if m_resp.clicked() { actions.push(ModAction::Numeric(m.id.clone(), (*value - *step).max(*min))); }
                                if p_resp.clicked() { actions.push(ModAction::Numeric(m.id.clone(), (*value + *step).min(*max))); }
                                if (*max - *min).abs() > 1e-6 {
                                    let track = Rect::from_min_max(pos2(num_x + 4.0, cy + 10.0), pos2(num_x + 104.0, cy + 20.0));
                                    let s_resp = le.interact(track, le.id().with(("gd_slide", m.id.clone(), cat_key.clone())), Sense::click_and_drag());
                                    let frac = ((*value - *min) / (*max - *min)).clamp(0.0, 1.0);
                                    let ty = cy + 15.0;
                                    lp.line_segment([pos2(track.left(), ty), pos2(track.right(), ty)], Stroke::new(3.0_f32, rgba(255, 255, 255, 32)));
                                    let kx = track.left() + frac * track.width();
                                    lp.line_segment([pos2(track.left(), ty), pos2(kx, ty)], Stroke::new(3.0_f32, CYAN));
                                    let active_s = s_resp.hovered() || s_resp.dragged();
                                    lp.circle_filled(pos2(kx, ty), if active_s { 5.2 } else { 4.2 }, WHITE);
                                    if s_resp.dragged() || s_resp.clicked() {
                                        if let Some(ptr) = s_resp.interact_pointer_pos() {
                                            let t = ((ptr.x - track.left()) / track.width()).clamp(0.0, 1.0);
                                            let raw = *min + t * (*max - *min);
                                            let snapped = if *step > 0.0 {
                                                (*min + ((raw - *min) / *step).round() * *step).clamp(*min, *max)
                                            } else {
                                                raw.clamp(*min, *max)
                                            };
                                            actions.push(ModAction::Numeric(m.id.clone(), snapped));
                                        }
                                    }
                                }
                            }
                            ModKind::Action { count, .. } => {
                                let apply_rect = Rect::from_min_size(pos2(seg_x, cy - 12.0), vec2(72.0, 24.0));
                                let a_resp = le.interact(apply_rect, le.id().with(("gd_apply", m.id.clone(), cat_key.clone())), Sense::click());
                                lp.rect_filled(apply_rect, 12.0, if a_resp.hovered() { Color32::from_rgb(248, 249, 251) } else { rgba(255, 255, 255, 230) });
                                lp.text(apply_rect.center(), Align2::CENTER_CENTER, format!("Aplicar · {}", count), fid(9.8, FONT_BOLD), INK);
                                if a_resp.clicked() { actions.push(ModAction::ActionRun(m.id.clone())); }
                            }
                        }
                        // Atajo: píldora compacta como las cajas F1… de Wand; atajos duales apilados.
                        let hk_resp = le.interact(hotkey_rect, le.id().with(("gd_hk", m.id.clone(), cat_key.clone())), Sense::click());
                        if dual_parts.is_empty() {
                            lp.rect_filled(hotkey_rect, 8.0, if is_capturing { rgba(30, 66, 72, 235) } else if hk_resp.hovered() { rgba(86, 90, 100, 225) } else { rgba(52, 56, 65, 215) });
                            lp.rect_stroke(hotkey_rect, 8.0, Stroke::new(1.0_f32, if is_capturing { CYAN } else { rgba(255, 255, 255, 18) }), StrokeKind::Inside);
                            let hk_font = fid(10.6, FONT_BOLD);
                            let hk_galley = truncated_galley(&lp, &hk_txt, hk_font, WHITE, hk_w - 6.0);
                            lp.galley(pos2(hotkey_rect.center().x - hk_galley.size().x * 0.5, hotkey_rect.center().y - hk_galley.size().y * 0.5), hk_galley, WHITE);
                        } else {
                            for (i, part) in dual_parts.iter().enumerate() {
                                let py = cy - 11.0 + i as f32 * 22.0;
                                let n = part.chars().count();
                                let pw = if n <= 2 { 36.0 } else if n <= 9 { 70.0 } else { hk_col_w };
                                let pr = Rect::from_center_size(pos2(hk_center_x, py), vec2(pw, 20.0));
                                lp.rect_filled(pr, 7.0, if hk_resp.hovered() { rgba(86, 90, 100, 225) } else { rgba(52, 56, 65, 215) });
                                lp.rect_stroke(pr, 7.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 18)), StrokeKind::Inside);
                                let pg = truncated_galley(&lp, part, fid(9.4, FONT_BOLD), WHITE, pw - 6.0);
                                lp.galley(pos2(pr.center().x - pg.size().x * 0.5, pr.center().y - pg.size().y * 0.5), pg, WHITE);
                            }
                        }
                        if hk_resp.clicked() { actions.push(ModAction::Capture(m.id.clone())); }
                        y += 44.0;
                    }
                }
                y += 18.0;
            }
            le.memory_mut(|m| m.data.insert_temp(collapsed_key, collapsed));

            // ───────────────────────── Debajo de los grupos: Desbloquear / Vídeo / Sugerir / créditos ─────────────────────────
            let card_x = left_rect.left();
            let card_w = left_w;
            let mut sy = left_rect.top() + mods_h + 12.0;
            // Botón "Desbloquear mods guardados": solo visible mientras los mods guardados están bloqueados.
            if !app.state.settings.save_mods_enabled {
                let unlock_r = Rect::from_min_size(pos2(card_x + 2.0, sy), vec2(242.0, 34.0));
                let unlock_resp = le.interact(unlock_r, le.id().with("gd_unlock_saved"), Sense::click());
                lp.rect_filled(unlock_r, 17.0, if unlock_resp.hovered() { rgba(255, 255, 255, 34) } else { rgba(255, 255, 255, 18) });
                lp.rect_stroke(unlock_r, 17.0, Stroke::new(1.2_f32, YELLOW), StrokeKind::Inside);
                draw_lock(&lp, pos2(unlock_r.left() + 21.0, unlock_r.center().y), WHITE, false);
                lp.text(pos2(unlock_r.left() + 40.0, unlock_r.center().y), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "Desbloquear mods guardados", "Unlock saved mods"), fid(11.6, FONT_BOLD), WHITE);
                if unlock_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    app.state.settings.save_mods_enabled = true;
                    app.mark_dirty();
                    app.notify(crox_core::i18n::tr(lang, "Mods guardados desbloqueados.", "Saved mods unlocked."), false);
                }
                sy += 46.0;
            } else {
                // Con PRO activo, la sección Vídeo va unida al panel de mods igual que en Wand.
                sy = left_rect.top() + mods_h;
                lp.rect_filled(Rect::from_min_size(pos2(card_x, sy - 10.0), vec2(card_w, 20.0)), 0.0, Color32::from_rgb(33, 35, 40));
            }
            let mut new_dur: Option<u32> = None;
            {
                // Sección Vídeo integrada al panel (misma geometría que Wand: 697 x 197).
                let video_h = 197.0_f32;
                let vpanel = Rect::from_min_size(pos2(card_x, sy), vec2(card_w, video_h));
                let sx = (card_w / 697.0).max(0.82);
                let px = |dx: f32| card_x + dx * sx;
                let pw = |dw: f32| dw * sx;
                lp.rect_filled(vpanel, 10.0, Color32::from_rgb(33, 35, 40));
                // Cabecera plegable «Vídeo» con icono de película y doble chevron.
                let hcy = vpanel.top() + 20.0;
                let vic = Rect::from_center_size(pos2(px(20.0), hcy), vec2(15.0, 12.0));
                lp.rect_stroke(vic, 2.0, Stroke::new(1.3_f32, WHITE), StrokeKind::Inside);
                lp.add(Shape::convex_polygon(vec![pos2(vic.left() + 5.2, hcy - 2.6), pos2(vic.left() + 5.2, hcy + 2.6), pos2(vic.left() + 9.6, hcy)], WHITE, Stroke::NONE));
                lp.text(pos2(px(40.0), hcy), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "Vídeo", "Video"), fid(13.2, FONT_BOLD), WHITE);
                draw_chevron(&lp, pos2(vpanel.right() - 24.0, hcy - 3.2), false, rgba(255, 255, 255, 200), 3.2);
                draw_chevron(&lp, pos2(vpanel.right() - 24.0, hcy + 3.2), true, rgba(255, 255, 255, 200), 3.2);
                // Fila 1: Capturar clip — botón GRABAR + atajo Ctrl+\.
                let r1y = vpanel.top() + 65.0;
                lp.text(pos2(px(40.0), r1y), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "Capturar clip", "Capture clip"), fid(11.8, FONT_SEMI), rgba(255, 255, 255, 225));
                let rec_r = Rect::from_center_size(pos2(px(321.0 + 37.0), r1y), vec2(pw(74.0), 28.0));
                let rec_resp = le.interact(rec_r, le.id().with("gd_video_record"), Sense::click());
                let rec_bg = if is_session {
                    if rec_resp.hovered() { Color32::from_rgb(248, 255, 120) } else { YELLOW }
                } else {
                    rgba(118, 124, 52, 235)
                };
                lp.rect_filled(rec_r, 14.0, rec_bg);
                let rec_fg = if is_session { INK } else { rgba(255, 255, 255, 185) };
                let rec_g = truncated_galley(&lp, crox_core::i18n::tr(lang, "GRABAR", "RECORD"), fid(9.6, FONT_BOLD), rec_fg, rec_r.width() - 8.0);
                lp.galley(pos2(rec_r.center().x - rec_g.size().x * 0.5, rec_r.center().y - rec_g.size().y * 0.5), rec_g, rec_fg);
                if rec_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    app.notify(crox_core::i18n::tr(lang, "Usa Ctrl+\\ o la carpeta de capturas en Configuración → Momentos destacados.", "Use Ctrl+\\ or the captures folder under Settings → Highlights."), false);
                }
                let hk_r = Rect::from_center_size(pos2(px(414.0 + 24.5), r1y), vec2(pw(49.0), 28.0));
                let hk_resp = le.interact(hk_r, le.id().with("gd_clip_hotkey"), Sense::click());
                lp.rect_filled(hk_r, 6.0, if hk_resp.hovered() { rgba(70, 75, 84, 235) } else { rgba(48, 52, 60, 235) });
                lp.rect_stroke(hk_r, 6.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 18)), StrokeKind::Inside);
                lp.text(hk_r.center(), Align2::CENTER_CENTER, "Ctrl+\\", fid(9.8, FONT_BOLD), WHITE);
                // Fila 2: Duración del clip — ComboBox 15/30/45/60 s alineado con las filas.
                let r2y = vpanel.top() + 113.0;
                lp.text(pos2(px(40.0), r2y), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "Duración del clip", "Clip duration"), fid(11.8, FONT_SEMI), rgba(255, 255, 255, 225));
                let options = [15u32, 30, 45, 60];
                let raw_dur = app.state.settings.clip_buffer_secs;
                let cur = *options.iter().min_by_key(|o| (**o as i64 - raw_dur as i64).abs()).unwrap_or(&30);
                let combo_rect = Rect::from_min_size(pos2(px(234.0), r2y - 14.0), vec2(pw(161.0), 28.0));
                let mut dur_ui = le.new_child(UiBuilder::new().max_rect(combo_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
                dur_ui.spacing_mut().interact_size.y = 28.0;
                dur_ui.spacing_mut().button_padding = vec2(10.0, 5.0);
                dur_ui.visuals_mut().widgets.inactive.bg_fill = Color32::from_rgb(49, 53, 60);
                dur_ui.visuals_mut().widgets.hovered.bg_fill = Color32::from_rgb(62, 67, 76);
                dur_ui.visuals_mut().widgets.inactive.corner_radius = egui::CornerRadius::same(6);
                dur_ui.visuals_mut().widgets.hovered.corner_radius = egui::CornerRadius::same(6);
                dur_ui.visuals_mut().widgets.active.corner_radius = egui::CornerRadius::same(6);
                egui::ComboBox::from_id_salt("gd_clip_duration")
                    .selected_text(egui::RichText::new(format!("{} s", cur)).size(11.0).color(WHITE))
                    .width((combo_rect.width() - 16.0).max(80.0))
                    .show_ui(&mut dur_ui, |ui| {
                        for opt in options {
                            if ui.selectable_label(cur == opt, format!("{} s", opt)).clicked() {
                                new_dur = Some(opt);
                            }
                        }
                    });
                // Fila 3: Configuración avanzada (2 líneas) + botón amarillo «CONFIGURACIÓN DE VÍDEO».
                let r3y = vpanel.top() + 167.0;
                lp.text(pos2(px(40.0), r3y - 8.0), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "Configuración", "Advanced"), fid(11.4, FONT_SEMI), rgba(255, 255, 255, 215));
                lp.text(pos2(px(40.0), r3y + 8.0), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "avanzada de vídeo", "video settings"), fid(11.4, FONT_SEMI), rgba(255, 255, 255, 215));
                let cfg_r = Rect::from_center_size(pos2(px(209.0 + 93.0), r3y), vec2(pw(186.0), 28.0));
                let cfg_resp = le.interact(cfg_r, le.id().with("gd_video_cfg"), Sense::click());
                lp.rect_filled(cfg_r, 6.0, if cfg_resp.hovered() { Color32::from_rgb(252, 255, 140) } else { YELLOW });
                let cfg_g = truncated_galley(&lp, crox_core::i18n::tr(lang, "CONFIGURACIÓN DE VÍDEO", "VIDEO SETTINGS"), fid(8.8, FONT_SEMI), INK, cfg_r.width() - 10.0);
                lp.galley(pos2(cfg_r.center().x - cfg_g.size().x * 0.5, cfg_r.center().y - cfg_g.size().y * 0.5), cfg_g, INK);
                if cfg_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    app.settings_section = crate::app::SettingsSection::Highlights;
                    app.show_settings_overlay = true;
                }
            }
            if let Some(nd) = new_dur {
                app.state.settings.clip_buffer_secs = nd;
                app.mark_dirty();
            }
            sy += 197.0 + 12.0;
            {
                // Banner morado «¿Se te ha ocurrido una idea?» + botón Sugerir un mod.
                let icard = Rect::from_min_size(pos2(card_x, sy), vec2(card_w, 52.0));
                // Degradado horizontal suave (morado oscuro → magenta) con esquinas redondeadas.
                let grad_c = |t: f32| -> Color32 {
                    let a = [92.0_f32, 27.0, 108.0];
                    let b = [178.0_f32, 68.0, 202.0];
                    Color32::from_rgb(
                        (a[0] + (b[0] - a[0]) * t).round() as u8,
                        (a[1] + (b[1] - a[1]) * t).round() as u8,
                        (a[2] + (b[2] - a[2]) * t).round() as u8,
                    )
                };
                lp.rect_filled(icard, 10.0, grad_c(0.0));
                let gx0 = icard.left() + 10.0;
                let gx1 = icard.right() - 19.0;
                let gsteps = 44usize;
                for i in 0..gsteps {
                    let t0 = i as f32 / (gsteps - 1) as f32;
                    let xa = gx0 + (gx1 - gx0) * i as f32 / gsteps as f32;
                    let xb = gx0 + (gx1 - gx0) * (i + 1) as f32 / gsteps as f32;
                    lp.rect_filled(Rect::from_min_max(pos2(xa, icard.top()), pos2(xb + 0.8, icard.bottom())), 0.0, grad_c(t0));
                }
                lp.rect_filled(Rect::from_min_max(pos2(icard.right() - 20.0, icard.top()), icard.max), 10.0, grad_c(1.0));
                lp.rect_stroke(icard, 10.0, Stroke::new(1.0_f32, rgba(255, 255, 255, 16)), StrokeKind::Inside);
                let mc = pos2(icard.left() + 26.0, icard.center().y);
                lp.rect_stroke(Rect::from_center_size(mc, vec2(15.0, 12.0)), 3.0, Stroke::new(1.5_f32, WHITE), StrokeKind::Inside);
                lp.add(Shape::convex_polygon(vec![pos2(mc.x - 4.5, mc.y + 5.6), pos2(mc.x - 1.5, mc.y + 5.6), pos2(mc.x - 5.5, mc.y + 9.0)], rgba(255, 255, 255, 220), Stroke::NONE));
                let title_g = lp.layout_no_wrap(crox_core::i18n::tr(lang, "¿Se te ha ocurrido una idea?", "Got an idea?").to_owned(), fid(12.2, FONT_BOLD), WHITE);
                let tx = icard.left() + 44.0;
                lp.galley(pos2(tx, icard.center().y - title_g.size().y * 0.5), title_g.clone(), WHITE);
                let sbtn = Rect::from_center_size(pos2(icard.right() - 16.0 - 61.5, icard.center().y), vec2(123.0, 32.0));
                let desc_x = tx + title_g.size().x + 14.0;
                let desc_avail = (sbtn.left() - 12.0 - desc_x).max(0.0);
                if desc_avail > 40.0 {
                    let desc_g = truncated_galley(&lp, crox_core::i18n::tr(lang, "¡Dinos qué quieres que creemos!", "Tell us what to build next!"), fid(11.2, FONT_SEMI), rgba(255, 255, 255, 220), desc_avail);
                    lp.galley(pos2(desc_x, icard.center().y - desc_g.size().y * 0.5), desc_g, rgba(255, 255, 255, 220));
                }
                let sresp = le.interact(sbtn, le.id().with("gd_suggest_mod"), Sense::click());
                lp.rect_filled(sbtn, 16.0, if sresp.hovered() { WHITE } else { rgba(255, 255, 255, 238) });
                let sbtn_g = truncated_galley(&lp, crox_core::i18n::tr(lang, "Sugerir un mod", "Suggest a mod"), fid(10.8, FONT_BOLD), INK, sbtn.width() - 14.0);
                lp.galley(pos2(sbtn.center().x - sbtn_g.size().x * 0.5, sbtn.center().y - sbtn_g.size().y * 0.5), sbtn_g, INK);
                if sresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    app.game_tab = GameTab::Tools;
                }
            }
            sy += 52.0 + 12.0;
            {
                // Créditos en 3 columnas (Jugado por · Debate · Creado por), como la ficha de Wand.
                let ccard = Rect::from_min_size(pos2(card_x, sy), vec2(card_w, 104.0));
                lp.rect_filled(ccard, 10.0, Color32::from_rgb(33, 35, 40));
                let sx = (card_w / 697.0).max(0.82);
                let c1 = card_x + 24.0 * sx;
                let c2 = card_x + 244.0 * sx;
                let c3 = card_x + 464.0 * sx;
                let lab_y = ccard.top() + 40.0;
                let val_y = ccard.top() + 67.0;
                let lab_col = rgba(255, 255, 255, 155);
                let val_col = WHITE;
                lp.text(pos2(c1, lab_y), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "Jugado por", "Played by"), fid(10.8, FONT_SEMI), lab_col);
                let players_fallback = crox_core::i18n::tr(lang, "Comunidad local", "Local community");
            let players = if game.players_label.trim().is_empty() || game.players_label.starts_with("AppID") { players_fallback } else { game.players_label.as_str() };
                lp.text(pos2(c1, val_y), Align2::LEFT_CENTER, players, fid(12.2, FONT_BOLD), val_col);
                lp.text(pos2(c2, lab_y), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "¿Tienes una pregunta?", "Got a question?"), fid(10.8, FONT_SEMI), lab_col);
                let debate_lbl = crox_core::i18n::tr(lang, "Debate", "Discussion");
                lp.text(pos2(c2, val_y), Align2::LEFT_CENTER, debate_lbl, fid(12.0, FONT_BOLD), val_col);
                let deb_w = lp.layout_no_wrap(debate_lbl.to_string(), fid(12.0, FONT_BOLD), val_col).size().x;
                let ac = pos2(c2 + deb_w + 12.0, val_y);
                lp.line_segment([ac + vec2(-3.5, 3.5), ac + vec2(3.5, -3.5)], Stroke::new(1.5_f32, val_col));
                lp.line_segment([ac + vec2(-1.5, -3.5), ac + vec2(3.5, -3.5)], Stroke::new(1.5_f32, val_col));
                lp.line_segment([ac + vec2(3.5, -3.5), ac + vec2(3.5, 1.5)], Stroke::new(1.5_f32, val_col));
                lp.text(pos2(c3, lab_y), Align2::LEFT_CENTER, crox_core::i18n::tr(lang, "Creado por", "Created by"), fid(10.8, FONT_SEMI), lab_col);
                let av = pos2(c3 + 8.5, val_y);
                lp.circle_filled(av, 8.5, Color32::from_rgb(0x30, 0x38, 0x44));
                lp.circle_filled(pos2(av.x, av.y - 2.6), 2.6, rgba(255, 255, 255, 180));
                lp.add(Shape::convex_polygon(vec![pos2(av.x - 5.2, av.y + 5.0), pos2(av.x - 2.6, av.y + 1.0), pos2(av.x + 2.6, av.y + 1.0), pos2(av.x + 5.2, av.y + 5.0)], rgba(255, 255, 255, 180), Stroke::NONE));
                let creator_fallback = crox_core::i18n::tr(lang, "Perfil local · Crox", "Local profile · Crox");
            let creator = if game.creator.trim().is_empty() || game.creator == "Crox Catalog" { creator_fallback } else { game.creator.as_str() };
                lp.text(pos2(c3 + 24.0, val_y), Align2::LEFT_CENTER, creator, fid(12.2, FONT_BOLD), val_col);
            }

            // ───────────────────────── Columna derecha: miniatura de mapa o reproductor, anuncio y pie PRO
            let mut re = ui.new_child(
                UiBuilder::new()
                    .max_rect(right_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let rp = re.painter().clone();
            let lower_top: f32;
            if game.features.map && app.state.settings.maps_enabled {
                // Juegos con mapa (8): miniatura 400×140 con el map_bg real o mapa táctico vectorial.
                let thumb_h = 140.0_f32;
                let thumb = Rect::from_min_size(right_rect.min, vec2(right_rect.width(), thumb_h));
                crate::ui::maps::render_thumb(app, &mut re, &game, thumb);
                let map_label = format!("{} {}", crox_core::i18n::tr(lang, "Mapa de", "Map of"), crate::ui::maps::map_display_name(&game));
                let lg = truncated_galley(&rp, &map_label, fid(12.0, FONT_BOLD), WHITE, thumb.width() - 96.0);
                let lab_rect = Rect::from_min_size(pos2(thumb.left() + 10.0, thumb.top() + 8.0), vec2(lg.size().x + 36.0, 26.0));
                rp.rect_filled(lab_rect, 8.0, rgba(16, 18, 22, 200));
                draw_pin(&rp, Rect::from_center_size(pos2(lab_rect.left() + 16.0, lab_rect.center().y), vec2(10.0, 12.0)), WHITE, true);
                rp.galley(pos2(lab_rect.left() + 27.0, lab_rect.center().y - lg.size().y * 0.5), lg, WHITE);
                // Esquinas de "ampliar" arriba a la derecha.
                let ex = thumb.right() - 18.0;
                let ey = thumb.top() + 21.0;
                for (hx, hy) in [(-5.0_f32, -5.0_f32), (5.0, -5.0), (-5.0, 5.0), (5.0, 5.0)] {
                    let sx = if hx < 0.0 { 1.0 } else { -1.0 };
                    let sy = if hy < 0.0 { 1.0 } else { -1.0 };
                    let c = pos2(ex + hx, ey + hy);
                    rp.line_segment([c, c + vec2(5.0 * sx, 0.0)], Stroke::new(1.5_f32, WHITE));
                    rp.line_segment([c, c + vec2(0.0, 5.0 * sy)], Stroke::new(1.5_f32, WHITE));
                }
                let map_resp = re.interact(thumb, re.id().with("gd_rail_map"), Sense::click());
                if map_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    app.selected_map_game = game.id.clone();
                    app.map_explorer = true;
                    app.navigate(Route::Maps);
                }
                lower_top = thumb_h + 16.0;
            } else {
                // Juegos sin mapa: reproductor de vídeo 400×225 (cabecera + guía + barra de controles).
                let top_card_h = 225.0;
                let top_card = Rect::from_min_size(right_rect.min, vec2(right_rect.width(), top_card_h));
                rp.rect_filled(top_card, 10.0, Color32::from_rgb(31, 32, 36));
                let guide_title = format!("Guía de Crox · {}", game.title);
                let gtitle = truncated_galley(&rp, &guide_title, fid(11.2, FONT_BOLD), WHITE, right_rect.width() - 24.0);
                rp.galley(pos2(right_rect.left() + 12.0, right_rect.top() + 8.0), gtitle, WHITE);
                let stage = Rect::from_min_max(pos2(right_rect.left() + 5.0, right_rect.top() + 26.0), pos2(right_rect.right() - 1.0, right_rect.top() + 196.0));
                rp.rect_filled(stage, 2.0, Color32::from_rgb(48, 48, 48));
                // Anillo central (misma composición visual que la guía de Wand; Crox no incrusta vídeo).
                let ring_c = stage.center();
                rp.circle_stroke(ring_c, 26.0, Stroke::new(10.0_f32, Color32::from_rgb(126, 126, 128)));
                let mut prev = ring_c + vec2(26.0 * (-125.0_f32).to_radians().cos(), 26.0 * (-125.0_f32).to_radians().sin());
                for i in 1..=22 {
                    let ang = (-125.0_f32 + 85.0 * i as f32 / 22.0).to_radians();
                    let q = ring_c + vec2(26.0 * ang.cos(), 26.0 * ang.sin());
                    rp.line_segment([prev, q], Stroke::new(10.0_f32, Color32::from_rgb(236, 236, 238)));
                    prev = q;
                }
                // Barra de controles (decorativa, como la vista de vídeo de Wand).
                let bar = Rect::from_min_max(pos2(right_rect.left() + 5.0, right_rect.top() + 196.0), pos2(right_rect.right() - 1.0, right_rect.top() + top_card_h));
                rp.rect_filled(bar, 2.0, Color32::from_rgb(35, 35, 35));
                let bcy = bar.center().y;
                draw_play(&rp, pos2(bar.left() + 19.0, bcy), WHITE, 10.0);
                // muted speaker glyph
                let mx = bar.left() + 45.0;
                rp.add(Shape::convex_polygon(vec![pos2(mx - 6.0, bcy - 3.0), pos2(mx - 2.0, bcy - 3.0), pos2(mx + 2.0, bcy - 6.0), pos2(mx + 2.0, bcy + 6.0), pos2(mx - 2.0, bcy + 3.0), pos2(mx - 6.0, bcy + 3.0)], WHITE, Stroke::NONE));
                rp.line_segment([pos2(mx + 4.0, bcy - 4.0), pos2(mx + 8.0, bcy + 4.0)], Stroke::new(1.4_f32, WHITE));
                rp.line_segment([pos2(mx + 8.0, bcy - 4.0), pos2(mx + 4.0, bcy + 4.0)], Stroke::new(1.4_f32, WHITE));
                let track_x = bar.left() + 64.0;
                let track_w = 62.0_f32.min(bar.width() * 0.22);
                rp.line_segment([pos2(track_x, bcy), pos2(track_x + track_w, bcy)], Stroke::new(2.0_f32, rgba(255, 255, 255, 40)));
                let played = track_w * 0.26;
                rp.line_segment([pos2(track_x, bcy), pos2(track_x + played, bcy)], Stroke::new(2.0_f32, YELLOW));
                rp.circle_filled(pos2(track_x + played, bcy), 5.0, WHITE);
                rp.text(pos2(bar.right() - 104.0, bcy), Align2::LEFT_CENTER, "00:00", fid(11.0, FONT_BOLD), WHITE);
                let cc = Rect::from_center_size(pos2(bar.right() - 60.0, bcy), vec2(18.0, 12.0));
                rp.rect_filled(cc, 2.0, WHITE);
                rp.text(cc.center(), Align2::CENTER_CENTER, "CC", fid(6.8, FONT_EXTRA), INK);
                let fx = bar.right() - 22.0;
                for (hx, hy) in [(-5.0_f32, -5.0_f32), (5.0, -5.0), (-5.0, 5.0), (5.0, 5.0)] {
                    let sx = if hx < 0.0 { 1.0 } else { -1.0 };
                    let sy = if hy < 0.0 { 1.0 } else { -1.0 };
                    let c = pos2(fx + hx, bcy + hy);
                    rp.line_segment([c, c + vec2(5.0 * sx, 0.0)], Stroke::new(1.5_f32, WHITE));
                    rp.line_segment([c, c + vec2(0.0, 5.0 * sy)], Stroke::new(1.5_f32, WHITE));
                }
                lower_top = top_card_h + 14.0;
            }
            // Panel inferior: tarjeta de anuncio ("Report ad") + pie PRO de Crox.
            let lower = Rect::from_min_max(pos2(right_rect.left(), right_rect.top() + lower_top), right_rect.max);
            rp.rect_filled(lower, 0.0, Color32::from_rgb(38, 41, 45));
            let banner_h = 44.0;
            let banner = Rect::from_min_max(pos2(lower.left(), lower.bottom() - banner_h), lower.max);
            // Tarjeta de anuncio (Wand muestra aquí el anuncio con "Report ad").
            let ad_card = Rect::from_min_max(pos2(lower.left() + 12.0, lower.top() + 6.0), pos2(lower.right() - 12.0, banner.top() - 10.0));
            if ad_card.height() > 40.0 {
                rp.rect_filled(ad_card, 10.0, Color32::from_rgb(33, 36, 40));
                rp.text(pos2(ad_card.center().x, ad_card.bottom() - 18.0), Align2::CENTER_CENTER, "Report ad", fid(11.0, FONT_SEMI), rgba(255, 255, 255, 190));
            }
            rp.line_segment([pos2(banner.left() + 10.0, banner.top()), pos2(banner.right() - 10.0, banner.top())], Stroke::new(1.0_f32, rgba(255, 255, 255, 14)));
            let cta = Rect::from_min_size(pos2(banner.right() - 12.0 - 112.0, banner.center().y - 15.0), vec2(112.0, 30.0));
            let promo = crox_core::i18n::tr(lang, "Elimina anuncios con Crox", "Remove ads with Crox");
            let pfont = fid(11.8, FONT_BOLD);
            let promo_max = (cta.left() - (lower.left() + 12.0) - 7.0 - 27.0 - 8.0).max(40.0);
            let promo_g = truncated_galley(&rp, promo, pfont, WHITE, promo_max);
            let pw = promo_g.size().x;
            rp.galley(pos2(lower.left() + 12.0, banner.center().y - promo_g.size().y * 0.5), promo_g, WHITE);
            let pb = Rect::from_min_size(pos2(lower.left() + 12.0 + pw + 7.0, banner.center().y - 7.5), vec2(27.0, 15.0));
            mesh_rect(&rp, pb, pro_a, pro_a, pro_b, pro_b);
            rp.text(pb.center(), Align2::CENTER_CENTER, "PRO", fid(8.0, FONT_EXTRA), WHITE);
            let cta_resp = re.interact(cta, re.id().with("gd_cta_pro"), Sense::click());
            rp.rect_filled(cta, 15.0, if cta_resp.hovered() { rgba(255, 255, 255, 28) } else { rgba(0, 0, 0, 0) });
            rp.rect_stroke(cta, 15.0, Stroke::new(1.2_f32, rgba(255, 255, 255, 170)), StrokeKind::Inside);
            let cta_g = truncated_galley(&rp, crox_core::i18n::tr(lang, "CÁMBIATE A PRO →", "UPGRADE TO PRO →"), fid(9.4, FONT_EXTRA), WHITE, (cta.width() - 12.0).max(40.0));
            rp.galley(pos2(cta.center().x - cta_g.size().x * 0.5, cta.center().y - cta_g.size().y * 0.5), cta_g, WHITE);
            if cta_resp.clicked() { app.show_pro_modal = true; }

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
