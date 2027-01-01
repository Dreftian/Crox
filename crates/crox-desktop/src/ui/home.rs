use egui::{Align2, Color32, CornerRadius, CursorIcon, Painter, Rect, Sense, Vec2};

use crate::app::{CroxApp, LibraryFilter, Route};
use crate::ui::{col, ease_out_cubic, fid, hover_progress, hover_rect, FONT_BOLD, FONT_EXTRA, FONT_SEMI};

const HERO_W: f32 = 442.0;
const HERO_H: f32 = 248.0;
#[allow(dead_code)]
const HERO_GAP: f32 = 14.0;
const CARD_GAP: f32 = 16.0;

const HERO_APIDS: [u32; 3] = [4115450, 1091500, 2272360];
const HERO_TITLES: [&str; 3] = [
    "Phantom Blade Zero",
    "Cyberpunk 2077",
    "Warhammer 40,000: Dawn of War IV",
];
const HERO_BADGES: [Option<&str>; 3] = [Some("NEW"), Some("UPDATE"), None];

#[cfg(test)]
const MY_GAMES: [u32; 13] = [
    2050650, 3764200, 2531310, 3378960, 287290, 2373990, 2246340, 2515020, 2651280, 1196590,
    2909400, 1030840, 1817190,
];
const POPULAR: [u32; 6] = [1091500, 394360, 1623730, 1245620, 739630, 2622380];
const RECENT: [u32; 6] = [3164330, 1272320, 1657630, 5489350, 2248760, 1304930];
#[allow(dead_code)]
const EXPLORE: [u32; 6] = [1091500, 394360, 1623730, 1245620, 1272320, 3164330];
const HIGHLIGHTS: [(&str, &str); 4] = [
    ("Red Dead Redemption 2 — misión completada", "#Game event"),
    ("Crimson Desert — múltiples eliminaciones", "#Game event"),
    ("Monster Hunter Wilds — misión completada", "#Game event"),
    ("ACE COMBAT 7 — combate aéreo", "#Game event"),
];
const COLLECTIONS: [&str; 9] = [
    "Favoritos",
    "Juegos con instalación gratis",
    "PC Game Pass",
    "Teletransportación",
    "Juegos con mapas",
    "Destacados automáticos",
    "Mods de precisión",
    "Overlay",
    "Guía del juego",
];

#[derive(Clone, Copy)]
struct HomeMetrics {
    viewport_w: f32,
    margin: f32,
    inner_w: f32,
    hero_w: f32,
    hero_h: f32,
    hero_gap: f32,
    card_w: f32,
    card_h: f32,
    compact: bool,
    canvas_rgb: [u8; 3],
}

/// Fluid home metrics: exact 1440×825 geometry on wide screens and progressively reflowed
/// columns below 1320 / 1080 px (sidebar shrinks, hero and row cards recalculate).
fn home_metrics(app: &CroxApp, ctx: &egui::Context, avail: f32) -> HomeMetrics {
    let profile = app.layout(ctx);
    let viewport_w = avail.max(120.0);
    let margin = profile.margin_x;
    let inner_w = (viewport_w - margin * 2.0).max(120.0);
    let hero_gap = if profile.compact { 12.0 } else { 14.0 };
    let hero_w = if profile.full_right {
        HERO_W
    } else if profile.compact {
        if inner_w < 560.0 { inner_w } else { ((inner_w - 16.0) / 2.0).clamp(300.0, 420.0) }
    } else {
        ((inner_w - 16.0) / 2.0).clamp(360.0, HERO_W)
    };
    let hero_h = (hero_w * HERO_H / HERO_W).round();
    let card_w = if inner_w < 430.0 { ((inner_w - 16.0) / 2.0).max(118.0) } else { 198.0 };
    let card_h = (card_w * 94.0 / 198.0).round();
    let canvas_rgb = app.palette().canvas;
    HomeMetrics { viewport_w, margin, inner_w, hero_w, hero_h, hero_gap, card_w, card_h, compact: profile.compact, canvas_rgb }
}

const ROW_PAD_Y: f32 = 4.0;

fn paint_h_fade(painter: &Painter, rect: Rect, rgb: [u8; 3], right_side: bool) {
    let c_clear = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 0);
    let c_solid = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 235);
    let (c_left, c_right) = if right_side { (c_clear, c_solid) } else { (c_solid, c_clear) };
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), c_left);
    mesh.colored_vertex(rect.right_top(), c_right);
    mesh.colored_vertex(rect.right_bottom(), c_right);
    mesh.colored_vertex(rect.left_bottom(), c_left);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn row_scroll_target_id(id: &str) -> egui::Id {
    egui::Id::new(("crox_home_row_target", id))
}

fn paint_row_edge_fade_and_chevrons(
    ui: &mut egui::Ui,
    id: &str,
    row_rect: Rect,
    content_w: f32,
    offset_x: f32,
    step: f32,
    m: &HomeMetrics,
    show_chevrons: bool,
) {
    let max_scroll = (content_w - row_rect.width()).max(0.0);
    if max_scroll <= 1.0 { return; }
    let fade_w = (m.margin + 26.0).min(row_rect.width() * 0.16);
    let painter = ui.painter();
    let show_left = offset_x > 2.0;
    let show_right = offset_x < max_scroll - 2.0;
    if show_left {
        let fr = Rect::from_min_max(row_rect.left_top(), egui::pos2(row_rect.left() + fade_w, row_rect.bottom()));
        paint_h_fade(painter, fr, m.canvas_rgb, false);
    }
    if show_right {
        let fr = Rect::from_min_max(egui::pos2(row_rect.right() - fade_w, row_rect.top()), row_rect.right_bottom());
        paint_h_fade(painter, fr, m.canvas_rgb, true);
    }
    if !show_chevrons { return; }
    let cy = row_rect.center().y;
    for (visible, is_left, cx) in [
        (show_left, true, row_rect.left() + 20.0),
        (show_right, false, row_rect.right() - 20.0),
    ] {
        if !visible { continue; }
        let center = egui::pos2(cx, cy);
        let br = Rect::from_center_size(center, egui::vec2(28.0, 28.0));
        let resp = ui.interact(br, ui.id().with(("home_row_chev", id, is_left)), Sense::click());
        let hovered = resp.hovered();
        let fill = if hovered {
            Color32::from_rgba_unmultiplied(64, 70, 79, 238)
        } else {
            Color32::from_rgba_unmultiplied(36, 40, 46, 205)
        };
        let p = ui.painter();
        p.circle_filled(center, 14.0, fill);
        p.circle_stroke(center, 14.0, egui::Stroke::new(1.0_f32, Color32::from_white_alpha(if hovered { 68 } else { 32 })));
        let s = egui::Stroke::new(1.8_f32, Color32::WHITE);
        let pts = if is_left {
            vec![egui::pos2(cx + 2.2, cy - 4.2), egui::pos2(cx - 2.2, cy), egui::pos2(cx + 2.2, cy + 4.2)]
        } else {
            vec![egui::pos2(cx - 2.2, cy - 4.2), egui::pos2(cx + 2.2, cy), egui::pos2(cx - 2.2, cy + 4.2)]
        };
        p.add(egui::Shape::line(pts, s));
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            let delta = if is_left { -step } else { step };
            let target = (offset_x + delta).clamp(0.0, max_scroll);
            ui.ctx().data_mut(|d| d.insert_temp(row_scroll_target_id(id), target));
            ui.ctx().request_repaint();
        }
    }
}

/// Wand-style home: fixed metrics at the reference window, fluid below, with the live library
/// row followed by popular/recent rails, trends, popular highlights and game collections.
pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let m = home_metrics(app, ui.ctx(), ui.available_width());
    ui.set_max_width(m.viewport_w);
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    ui.add_space(24.0);
    hero_title_row(app, ui, &m);
    ui.add_space(26.0);
    hero_row(app, ui, &m);

    ui.add_space(if m.compact { 24.0 } else { 35.0 });
    if section_header_action(ui, "Mis juegos", m.margin, Some("Ver todo")) {
        app.library_filter = LibraryFilter::All;
        app.library_search.clear();
        app.navigate(Route::Library);
    }
    ui.add_space(14.0);
    library_row(app, ui, &m);

    ui.add_space(29.0);
    if section_header_action(ui, "Más populares", m.margin, Some("Ver todo")) {
        app.library_filter = LibraryFilter::All;
        app.library_search.clear();
        app.navigate(Route::Library);
    }
    ui.add_space(13.0);
    card_row(app, ui, "crox_home_row_popular", &POPULAR, Some(1245620), &m);

    ui.add_space(29.0);
    if section_header_action(ui, "Nuevos y actualizados recientemente", m.margin, Some("Ver todo")) {
        app.library_filter = LibraryFilter::All;
        app.library_search.clear();
        app.navigate(Route::Library);
    }
    ui.add_space(13.0);
    card_row(app, ui, "crox_home_row_recent", &RECENT, None, &m);

    ui.add_space(30.0);
    section_header(ui, "Aspectos destacados populares", m.margin);
    ui.add_space(12.0);
    highlights_row(app, ui, &m);

    ui.add_space(30.0);
    section_header(ui, "Colecciones de juegos", m.margin);
    ui.add_space(16.0);
    collections_grid(app, ui, &m);

    ui.add_space(34.0);
    section_header(ui, "Próximos juegos", m.margin);
    ui.add_space(8.0);
    upcoming_section(app, ui, &m);

    ui.add_space(34.0);
    if section_header_action(ui, "Descubre Crox PRO", m.margin, Some("Ver todas las funciones")) {
        app.show_pro_modal = true;
    }
    ui.add_space(14.0);
    pro_features_section(app, ui, &m);

    ui.add_space(34.0);
    section_header(ui, "Explorar por plataforma", m.margin);
    ui.add_space(12.0);
    platforms_section(app, ui, &m);

    ui.add_space(34.0);
    section_header(ui, "Buscar por género", m.margin);
    ui.add_space(12.0);
    genre_chips(app, ui, &m);

    ui.add_space(34.0);
    if section_header_action(ui, "Juegos gratis en tendencia para instalar", m.margin, Some("Ver todo")) {
        app.library_filter = LibraryFilter::All;
        app.library_search.clear();
        app.navigate(Route::Library);
    }
    ui.add_space(13.0);
    free_trending_row(app, ui, &m);
    ui.add_space(56.0);
}

fn hero_title_row(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(m.viewport_w, 26.0), Sense::hover());
    let painter = ui.painter().clone();
    let cy = rect.center().y;
    let count = HERO_TITLES.len();
    let idx = app.hero_index % count;
    let arrow_inset = if m.margin < 25.0 { 34.0 } else { 41.0 };
    let max_title_w = (rect.width() - m.margin * 2.0 - 92.0).max(90.0);
    let title = crate::ui::truncated_galley(
        &painter,
        HERO_TITLES[idx],
        fid(if m.compact { 20.5 } else { 22.7 }, FONT_EXTRA),
        Color32::WHITE,
        max_title_w,
    );
    // The title fades/slides in while the carousel glides to the selected hero.
    let title_t = app.hero_anim_started.map(|s| ease_out_cubic(s.elapsed().as_secs_f32() / 0.22)).unwrap_or(1.0);
    let title_col = Color32::from_white_alpha((255.0 * (0.35 + 0.65 * title_t)) as u8);
    painter.galley(
        egui::pos2(rect.left() + m.margin - 8.0 * (1.0 - title_t), cy + 0.7 - title.size().y * 0.5),
        title,
        title_col,
    );

    let acy = cy + 4.0;
    let right_c = egui::pos2(rect.right() - arrow_inset, acy);
    let left_c = egui::pos2(right_c.x - 38.0, acy);
    for (center, is_left) in [(left_c, true), (right_c, false)] {
        let btn = Rect::from_center_size(center, egui::vec2(32.0, 32.0));
        let resp = ui.interact(btn, ui.id().with(("home_hero_arrow", is_left)), Sense::click());
        let ht = hover_progress(ui.ctx(), resp.id.with("h"), resp.hovered(), app.motion_enabled());
        // Wand: 32x32 discs (#56585C) with no glow halo.
        let bg = col([(86.0 + 16.0 * ht) as u8, (88.0 + 16.0 * ht) as u8, (92.0 + 16.0 * ht) as u8]);
        painter.circle_filled(center, 16.0, bg);
        let s = egui::Stroke::new(2.0_f32, Color32::WHITE);
        let pts = if is_left {
            vec![egui::pos2(center.x + 2.4, acy - 4.0), egui::pos2(center.x - 2.0, acy), egui::pos2(center.x + 2.4, acy + 4.0)]
        } else {
            vec![egui::pos2(center.x - 2.4, acy - 4.0), egui::pos2(center.x + 2.0, acy), egui::pos2(center.x - 2.4, acy + 4.0)]
        };
        painter.add(egui::Shape::line(pts, s));
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            let next = if is_left { (idx + count - 1) % count } else { (idx + 1) % count };
            app.hero_index = next;
            app.animate_hero_to(next as f32 * (m.hero_w + m.hero_gap));
        }
    }
}

fn hero_row(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    let step = m.hero_w + m.hero_gap;
    let viewport_w = m.viewport_w;
    let trailing = (viewport_w - m.margin - m.hero_w).max(m.margin);
    let cards_w = m.hero_w * HERO_APIDS.len() as f32 + m.hero_gap * (HERO_APIDS.len() as f32 - 1.0);
    let content_w = m.margin + cards_w + trailing;
    let max_scroll = (content_w - viewport_w).max(0.0);
    let mut scroll = egui::ScrollArea::horizontal()
        .id_salt("crox_home_hero_scroll")
        .max_width(viewport_w)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .drag_to_scroll(true)
        .auto_shrink([false, true]);
    if app.hero_anim_started.is_some() {
        let start = app.hero_anim_started.unwrap_or_else(std::time::Instant::now);
        let dur = if app.motion_enabled() { 0.26 } else { 0.0 };
        let t = if dur > 0.0 { (start.elapsed().as_secs_f32() / dur).clamp(0.0, 1.0) } else { 1.0 };
        let eased = 1.0 - (1.0 - t).powi(3);
        let target = app.hero_anim_to.clamp(0.0, max_scroll);
        let off = (app.hero_anim_from + (target - app.hero_anim_from) * eased).clamp(0.0, max_scroll);
        scroll = scroll.horizontal_scroll_offset(off);
        if t >= 1.0 {
            app.hero_anim_started = None;
        } else {
            ui.ctx().request_repaint();
        }
    } else if let Some(offset) = app.hero_scroll_to.take() {
        scroll = scroll.horizontal_scroll_offset(offset.clamp(0.0, max_scroll));
    } else if app.hero_offset > max_scroll + 1.0 {
        scroll = scroll.horizontal_scroll_offset(max_scroll);
    }
    let animating_now = app.hero_anim_started.is_some();
    let output = scroll.show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.vertical(|ui| {
            ui.add_space(ROW_PAD_Y);
            ui.horizontal(|ui| {
                ui.add_space(m.margin);
                for i in 0..HERO_APIDS.len() {
                    if i > 0 { ui.add_space(m.hero_gap); }
                    draw_hero_card(ui, app, i, m.hero_w, m.hero_h);
                }
                ui.add_space(trailing);
            });
            ui.add_space(ROW_PAD_Y);
        });
    });
    app.hero_offset = output.state.offset.x.clamp(0.0, max_scroll);
    paint_row_edge_fade_and_chevrons(ui, "crox_home_hero_scroll", output.inner_rect, content_w, app.hero_offset, step, m, false);
    if !animating_now {
        let centred = app.hero_offset + step * 0.5;
        app.hero_index = ((centred / step).floor() as usize).min(HERO_APIDS.len() - 1);
    }
}

fn draw_hero_card(ui: &mut egui::Ui, app: &mut CroxApp, index: usize, w: f32, h: f32) {
    let app_id = HERO_APIDS[index];
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), Sense::click());
    let painter = ui.painter().clone();
    let ht = hover_progress(ui.ctx(), resp.id.with("h"), resp.hovered(), app.motion_enabled());
    let vr = hover_rect(rect, ht, 4.0, 0.012);
    if ht > 0.01 {
        painter.rect_filled(rect.expand(2.0 + 2.0 * ht), 18.0, Color32::from_rgba_unmultiplied(66, 245, 150, (24.0 * ht) as u8));
    }
    painter.rect_filled(vr, 16.0, col([41, 45, 51]));
    if let Some(tid) = app.art.hero(app_id).or_else(|| app.art.row(app_id)) {
        egui::Image::new(egui::load::SizedTexture::new(tid, vr.size()))
            .fit_to_exact_size(vr.size())
            .corner_radius(CornerRadius::same(16))
            .paint_at(ui, vr);
    }
    if ht > 0.01 {
        painter.rect_filled(vr, 16.0, Color32::from_white_alpha((11.0 * ht) as u8));
        painter.rect_stroke(vr, 16.0, egui::Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, (60.0 * ht) as u8)), egui::StrokeKind::Inside);
    }
    if let Some(label) = HERO_BADGES[index] { draw_hero_badge(&painter, vr, label); }
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        app.open_store_or_game(app_id);
    }
}

fn draw_hero_badge(painter: &Painter, card: Rect, label: &str) {
    let text_col = col([8, 28, 30]);
    let g = painter.layout_no_wrap(label.to_owned(), fid(10.4, FONT_SEMI), text_col);
    let w = g.size().x + 12.0;
    let badge = Rect::from_min_size(egui::pos2(card.right() - 18.0 - w, card.top() + 18.0), egui::vec2(w, 18.0));
    let fill = match label {
        "NEW" => col([37, 255, 255]),
        "UPDATE" => col([122, 239, 244]),
        _ => col([58, 216, 217]),
    };
    painter.rect_filled(badge, 4.0, fill);
    painter.galley(egui::pos2(badge.left() + 6.0, badge.center().y - g.size().y * 0.5), g, text_col);
}

fn section_header(ui: &mut egui::Ui, text: &str, margin: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left() + margin, rect.center().y + 0.5),
        Align2::LEFT_CENTER,
        text,
        fid(15.5, FONT_BOLD),
        Color32::WHITE,
    );
}

/// Section header with an inline "Ver todo"-style link. Returns true when the link was clicked.
fn section_header_action(ui: &mut egui::Ui, text: &str, margin: f32, link: Option<&str>) -> bool {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), Sense::hover());
    let painter = ui.painter().clone();
    let title_font = fid(15.5, FONT_BOLD);
    let title_g = painter.layout_no_wrap(text.to_owned(), title_font.clone(), Color32::WHITE);
    let title_w = title_g.size().x;
    painter.galley(egui::pos2(rect.left() + margin, rect.center().y + 0.5 - title_g.size().y * 0.5), title_g, Color32::WHITE);
    let mut clicked = false;
    if let Some(label) = link {
        let link_font = fid(12.2, FONT_SEMI);
        let link_g = painter.layout_no_wrap(label.to_owned(), link_font, Color32::WHITE);
        let lw = link_g.size().x;
        let lh = link_g.size().y;
        let lx = rect.left() + margin + title_w + 14.0;
        let ly = rect.center().y + 0.5 - lh * 0.5;
        let hit = Rect::from_min_size(egui::pos2(lx - 6.0, rect.top() - 4.0), egui::vec2(lw + 12.0, rect.height() + 8.0));
        let resp = ui.interact(hit, ui.id().with(("home_section_link", text)), Sense::click());
        let col = if resp.hovered() { Color32::WHITE } else { col([214, 218, 226]) };
        painter.galley(egui::pos2(lx, ly), link_g, col);
        if resp.hovered() {
            let uy = ly + lh - 1.0;
            painter.line_segment([egui::pos2(lx, uy), egui::pos2(lx + lw, uy)], egui::Stroke::new(1.0_f32, Color32::from_white_alpha(170)));
        }
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            clicked = true;
        }
    }
    clicked
}

fn paint_star_outline(painter: &Painter, c: egui::Pos2, r: f32, color: Color32) {
    let mut pts: Vec<egui::Pos2> = Vec::with_capacity(10);
    for i in 0..10 {
        let rr = if i % 2 == 0 { r } else { r * 0.46 };
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        pts.push(egui::pos2(c.x + rr * a.cos(), c.y + rr * a.sin()));
    }
    painter.add(egui::Shape::closed_line(pts, egui::Stroke::new(1.6_f32, color)));
}

/// Wand-style hover overlay: dark gradient at the bottom of the cover with the title and a star.
fn paint_hover_caption(painter: &Painter, vr: Rect, title: &str, alpha: f32, radius: f32) {
    if alpha <= 0.01 { return; }
    let band_h = 42.0_f32.min(vr.height() * 0.5);
    let steps = 10;
    for i in 0..steps {
        let y0 = vr.bottom() - band_h + band_h * i as f32 / steps as f32;
        let y1 = y0 + band_h / steps as f32 + 0.5;
        let t = (i + 1) as f32 / steps as f32;
        let a = (alpha * 200.0 * t * t) as u8;
        let inset = if i >= steps - 2 { radius * 0.35 } else { 1.0 };
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(vr.left() + inset, y0), egui::pos2(vr.right() - inset, y1.min(vr.bottom() - 1.0))),
            0.0,
            Color32::from_black_alpha(a),
        );
    }
    let text_col = Color32::from_white_alpha((255.0 * alpha) as u8);
    let g = crate::ui::truncated_galley(painter, title, fid(12.4, FONT_SEMI), text_col, (vr.width() - 62.0).max(40.0));
    painter.galley(egui::pos2(vr.left() + 12.0, vr.bottom() - g.size().y - 10.0), g, text_col);
    paint_star_outline(painter, egui::pos2(vr.right() - 22.0, vr.bottom() - 18.0), 9.8, text_col);
}

fn card_row(app: &mut CroxApp, ui: &mut egui::Ui, id: &str, ids: &[u32], trophy_for: Option<u32>, m: &HomeMetrics) {
    let content_w = m.margin * 2.0 + m.card_w * ids.len() as f32 + CARD_GAP * (ids.len().saturating_sub(1) as f32);
    let mut scroll = egui::ScrollArea::horizontal()
        .id_salt(id)
        .max_width(m.viewport_w)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .drag_to_scroll(true)
        .auto_shrink([false, true]);
    if let Some(target) = ui.ctx().data_mut(|d| d.remove_temp::<f32>(row_scroll_target_id(id))) {
        scroll = scroll.horizontal_scroll_offset(target);
    }
    let output = scroll.show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.vertical(|ui| {
            ui.add_space(ROW_PAD_Y);
            ui.horizontal(|ui| {
                ui.add_space(m.margin);
                for (i, app_id) in ids.iter().enumerate() {
                    if i > 0 { ui.add_space(CARD_GAP); }
                    draw_row_card(ui, app, *app_id, trophy_for == Some(*app_id), m.card_w, m.card_h);
                }
                ui.add_space(m.margin);
            });
            ui.add_space(ROW_PAD_Y);
        });
    });
    paint_row_edge_fade_and_chevrons(ui, id, output.inner_rect, content_w, output.state.offset.x, (m.card_w + CARD_GAP) * 2.0, m, true);
}

struct LibraryCard {
    id: String,
    title: String,
    platform: String,
    steam_app_id: Option<u32>,
    accent: [u8; 3],
}

/// "Mis juegos" is the live library: only games currently installed in Steam or Epic appear.
fn library_row(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    let mut cards: Vec<LibraryCard> = app
        .state
        .games
        .iter()
        .filter(|g| !g.mods.is_empty())
        .map(|g| LibraryCard {
            id: g.id.clone(),
            title: g.title.clone(),
            platform: g.platform.clone(),
            steam_app_id: g.steam_app_id,
            accent: g.accent_rgb,
        })
        .collect();
    cards.sort_by(|a, b| {
        crate::app::wand_display_rank(a.steam_app_id)
            .cmp(&crate::app::wand_display_rank(b.steam_app_id))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    if cards.is_empty() {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(m.viewport_w, m.card_h + ROW_PAD_Y * 2.0), Sense::hover());
        let msg = "No se detectan juegos instalados en Steam o Epic Games. Instala uno y aparecerá aquí automáticamente.";
        let g = crate::ui::truncated_galley(ui.painter(), msg, fid(13.0, FONT_SEMI), col([156, 162, 174]), (rect.width() - m.margin * 2.0).max(100.0));
        ui.painter().galley(egui::pos2(rect.left() + m.margin, rect.center().y - g.size().y * 0.5), g, Color32::WHITE);
        return;
    }
    let id = "crox_home_row_games_live";
    let content_w = m.margin * 2.0 + m.card_w * cards.len() as f32 + CARD_GAP * (cards.len().saturating_sub(1) as f32);
    let mut scroll = egui::ScrollArea::horizontal()
        .id_salt(id)
        .max_width(m.viewport_w)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .drag_to_scroll(true)
        .auto_shrink([false, true]);
    if let Some(target) = ui.ctx().data_mut(|d| d.remove_temp::<f32>(row_scroll_target_id(id))) {
        scroll = scroll.horizontal_scroll_offset(target);
    }
    let output = scroll.show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.vertical(|ui| {
            ui.add_space(ROW_PAD_Y);
            ui.horizontal(|ui| {
                ui.add_space(m.margin);
                for (i, card) in cards.iter().enumerate() {
                    if i > 0 { ui.add_space(CARD_GAP); }
                    draw_library_card(ui, app, card, m.card_w, m.card_h);
                }
                ui.add_space(m.margin);
            });
            ui.add_space(ROW_PAD_Y);
        });
    });
    paint_row_edge_fade_and_chevrons(ui, id, output.inner_rect, content_w, output.state.offset.x, (m.card_w + CARD_GAP) * 2.0, m, true);
}

fn draw_library_card(ui: &mut egui::Ui, app: &mut CroxApp, card: &LibraryCard, w: f32, h: f32) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), Sense::click());
    let painter = ui.painter().clone();
    let ht = hover_progress(ui.ctx(), resp.id.with("h"), resp.hovered(), app.motion_enabled());
    let vr = hover_rect(rect, ht, 3.0, 0.016);
    let base = col([card.accent[0] / 4 + 28, card.accent[1] / 4 + 30, card.accent[2] / 4 + 34]);
    let radius = (h * 0.106).clamp(8.0, 10.0);
    if ht > 0.01 {
        let ac = card.accent;
        painter.rect_filled(rect.expand(1.5 + 1.5 * ht), radius + 1.0, Color32::from_rgba_unmultiplied(ac[0], ac[1], ac[2], (48.0 * ht) as u8));
    }
    painter.rect_filled(vr, radius, base);
    let tex = card.steam_app_id.and_then(|id| app.art.row(id)).or_else(|| card.steam_app_id.and_then(|id| app.art.icon(id)));
    if let Some(tid) = tex {
        egui::Image::new(egui::load::SizedTexture::new(tid, vr.size()))
            .fit_to_exact_size(vr.size())
            .corner_radius(CornerRadius::same(radius as u8))
            .paint_at(ui, vr);
    } else {
        let accent = col(card.accent);
        painter.rect_stroke(vr.shrink(1.0), radius, egui::Stroke::new(1.0_f32, accent.gamma_multiply(0.45)), egui::StrokeKind::Inside);
        let initial = card.title.chars().next().unwrap_or('?').to_uppercase().collect::<String>();
        painter.text(vr.left_top() + egui::vec2(14.0, 9.0), Align2::LEFT_TOP, initial, fid(34.0, FONT_EXTRA), accent);
        let g = crate::ui::truncated_galley(&painter, &card.title, fid(12.0, FONT_SEMI), Color32::WHITE, (w - 28.0).max(40.0));
        painter.galley(egui::pos2(vr.left() + 14.0, vr.bottom() - g.size().y - 11.0), g, Color32::WHITE);
        painter.text(vr.right_top() + egui::vec2(-12.0, 12.0), Align2::RIGHT_TOP, card.platform.as_str(), fid(8.5, FONT_SEMI), col([186, 191, 203]));
    }
    if ht > 0.01 {
        painter.rect_filled(vr, radius, Color32::from_white_alpha((12.0 * ht) as u8));
        painter.rect_stroke(vr, radius, egui::Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, (95.0 * ht) as u8)), egui::StrokeKind::Inside);
        paint_hover_caption(&painter, vr, &card.title, ht, radius);
    }
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        app.navigate(Route::Game(card.id.clone()));
    }
}

fn draw_row_card(ui: &mut egui::Ui, app: &mut CroxApp, app_id: u32, trophy: bool, w: f32, h: f32) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), Sense::click());
    let painter = ui.painter().clone();
    let ht = hover_progress(ui.ctx(), resp.id.with("h"), resp.hovered(), app.motion_enabled());
    let vr = hover_rect(rect, ht, 3.0, 0.016);
    let radius = (h * 0.106).clamp(8.0, 10.0);
    if ht > 0.01 { painter.rect_filled(rect.expand(1.5 + 1.5 * ht), radius + 1.0, Color32::from_rgba_unmultiplied(125, 211, 252, (42.0 * ht) as u8)); }
    painter.rect_filled(vr, radius, col([45, 49, 56]));
    if let Some(tid) = app.art.row(app_id) {
        egui::Image::new(egui::load::SizedTexture::new(tid, vr.size()))
            .fit_to_exact_size(vr.size())
            .corner_radius(CornerRadius::same(radius as u8))
            .paint_at(ui, vr);
    } else {
        let title = crate::ui::truncated_galley(&painter, title_for_appid(app_id), fid(12.0, FONT_SEMI), Color32::WHITE, (w - 20.0).max(40.0));
        painter.galley(egui::pos2(vr.center().x - title.size().x * 0.5, vr.center().y - title.size().y * 0.5), title, Color32::WHITE);
    }
    if ht > 0.01 {
        painter.rect_filled(vr, radius, Color32::from_white_alpha((12.0 * ht) as u8));
        painter.rect_stroke(vr, radius, egui::Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, (95.0 * ht) as u8)), egui::StrokeKind::Inside);
    }
    if ht > 0.01 { paint_hover_caption(&painter, vr, title_for_appid(app_id), ht, radius); }
    if trophy { draw_trophy_badge(&painter, vr); }
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        app.open_store_or_game(app_id);
    }
}

fn draw_trophy_badge(painter: &Painter, card: Rect) {
    let badge = Rect::from_min_size(egui::pos2(card.right() - 22.0, card.top() + 6.0), egui::vec2(16.0, 16.0));
    painter.rect_filled(badge, 4.0, col([246, 255, 54]));
    let c = badge.center();
    let dark = col([20, 22, 14]);
    painter.rect_filled(Rect::from_min_size(c + egui::vec2(-4.0, -4.2), egui::vec2(8.0, 5.0)), 2.0, dark);
    painter.rect_filled(Rect::from_min_size(c + egui::vec2(-1.0, 0.8), egui::vec2(2.0, 3.2)), 0.5, dark);
    painter.rect_filled(Rect::from_min_size(c + egui::vec2(-3.2, 4.0), egui::vec2(6.4, 1.6)), 0.5, dark);
    painter.circle_stroke(c + egui::vec2(-4.8, -1.8), 1.9, egui::Stroke::new(1.2_f32, dark));
    painter.circle_stroke(c + egui::vec2(4.8, -1.8), 1.9, egui::Stroke::new(1.2_f32, dark));
}

#[allow(dead_code)]
fn cover_uv(src_w: f32, src_h: f32, target_w: f32, target_h: f32) -> Rect {
    let target = target_w / target_h.max(1.0);
    let src = src_w / src_h.max(1.0);
    if src > target {
        let w = target / src;
        Rect::from_min_max(egui::pos2((1.0 - w) * 0.5, 0.0), egui::pos2((1.0 + w) * 0.5, 1.0))
    } else {
        let h = src / target;
        Rect::from_min_max(egui::pos2(0.0, (1.0 - h) * 0.5), egui::pos2(1.0, (1.0 + h) * 0.5))
    }
}

#[allow(dead_code)]
fn explore_row(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    let tw = if m.inner_w < 470.0 { ((m.inner_w - 12.0) / 2.0).max(110.0) } else { 195.0 };
    let th = 70.0;
    let id = "crox_home_explore";
    let gap = 12.0;
    let content_w = m.margin * 2.0 + tw * EXPLORE.len() as f32 + gap * (EXPLORE.len().saturating_sub(1) as f32);
    let mut scroll = egui::ScrollArea::horizontal()
        .id_salt(id)
        .max_width(m.viewport_w)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .drag_to_scroll(true)
        .auto_shrink([false, true]);
    if let Some(target) = ui.ctx().data_mut(|d| d.remove_temp::<f32>(row_scroll_target_id(id))) {
        scroll = scroll.horizontal_scroll_offset(target);
    }
    let output = scroll.show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.vertical(|ui| {
            ui.add_space(ROW_PAD_Y);
            ui.horizontal(|ui| {
                ui.add_space(m.margin);
                for (i, app_id) in EXPLORE.iter().enumerate() {
                    if i > 0 { ui.add_space(gap); }
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(tw, th), Sense::click());
                    let p = ui.painter().clone();
                    let ht = hover_progress(ui.ctx(), resp.id.with("h"), resp.hovered(), app.motion_enabled());
                    let vr = hover_rect(rect, ht, 2.0, 0.022);
                    if ht > 0.01 { p.rect_filled(rect.expand(1.0 + 2.0 * ht), 15.0, Color32::from_rgba_unmultiplied(125, 211, 252, (38.0 * ht) as u8)); }
                    p.rect_filled(vr, 14.0, col([36, 40, 46]));
                    if let Some(tid) = app.art.row(*app_id) {
                        let uv = cover_uv(396.0, 188.0, tw, th);
                        egui::Image::new(egui::load::SizedTexture::new(tid, vr.size()))
                            .uv(uv)
                            .fit_to_exact_size(vr.size())
                            .corner_radius(CornerRadius::same(14))
                            .paint_at(ui, vr);
                    }
                    if ht > 0.01 {
                        p.rect_filled(vr, 14.0, Color32::from_white_alpha((12.0 * ht) as u8));
                        p.rect_stroke(vr, 14.0, egui::Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(255, 255, 255, (75.0 * ht) as u8)), egui::StrokeKind::Inside);
                    }
                    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() { app.open_store_or_game(*app_id); }
                }
                ui.add_space(m.margin);
            });
            ui.add_space(ROW_PAD_Y);
        });
    });
    paint_row_edge_fade_and_chevrons(ui, id, output.inner_rect, content_w, output.state.offset.x, (tw + gap) * 2.0, m, true);
}

fn highlights_row(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    let hw: f32 = if m.inner_w < 560.0 { 260.0 } else if m.compact { 300.0 } else { 340.0 };
    let hh = (hw * 352.0 / 680.0).round();
    let id = "crox_home_highlights";
    let gap = 16.0;
    let content_w = m.margin * 2.0 + hw * HIGHLIGHTS.len() as f32 + gap * (HIGHLIGHTS.len().saturating_sub(1) as f32);
    let mut scroll = egui::ScrollArea::horizontal()
        .id_salt(id)
        .max_width(m.viewport_w)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .drag_to_scroll(true)
        .auto_shrink([false, true]);
    if let Some(target) = ui.ctx().data_mut(|d| d.remove_temp::<f32>(row_scroll_target_id(id))) {
        scroll = scroll.horizontal_scroll_offset(target);
    }
    let output = scroll.show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.vertical(|ui| {
            ui.add_space(ROW_PAD_Y);
            ui.horizontal(|ui| {
                ui.add_space(m.margin);
                for (i, (title, tag)) in HIGHLIGHTS.iter().enumerate() {
                    if i > 0 { ui.add_space(gap); }
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(hw, hh + 50.0), Sense::click());
                    let img = Rect::from_min_size(rect.min, egui::vec2(hw, hh));
                    let p = ui.painter().clone();
                    let ht = hover_progress(ui.ctx(), resp.id.with("h"), resp.hovered(), app.motion_enabled());
                    let vr = hover_rect(img, ht, 3.0, 0.018);
                    if ht > 0.01 { p.rect_filled(img.expand(1.0 + 2.0 * ht), 13.0, Color32::from_rgba_unmultiplied(255, 255, 255, (24.0 * ht) as u8)); }
                    p.rect_filled(vr, 12.0, col([36, 40, 46]));
                    if let Some(tid) = app.art.highlight(i) {
                        egui::Image::new(egui::load::SizedTexture::new(tid, vr.size()))
                            .fit_to_exact_size(vr.size())
                            .corner_radius(CornerRadius::same(12))
                            .paint_at(ui, vr);
                    }
                    let play = vr.center();
                    p.circle_filled(play, 22.0 + 1.5 * ht, Color32::from_rgba_unmultiplied(32, 36, 42, 180));
                    p.circle_stroke(play, 22.0 + 1.5 * ht, egui::Stroke::new(1.2_f32, Color32::from_white_alpha((40.0 + 120.0 * ht) as u8)));
                    let tri = vec![egui::pos2(play.x - 4.5, play.y - 8.0), egui::pos2(play.x + 8.0, play.y), egui::pos2(play.x - 4.5, play.y + 8.0)];
                    p.add(egui::Shape::convex_polygon(tri, Color32::WHITE, egui::Stroke::new(0.0_f32, Color32::TRANSPARENT)));
                    if ht > 0.01 { p.rect_filled(vr, 12.0, Color32::from_white_alpha((9.0 * ht) as u8)); }
                    let tg = crate::ui::truncated_galley(&p, title, fid(14.5, FONT_BOLD), Color32::WHITE, hw - 4.0);
                    p.galley(egui::pos2(img.left(), img.bottom() + 9.0), tg, Color32::WHITE);
                    p.text(egui::pos2(img.left() + 1.0, img.bottom() + 34.0), Align2::LEFT_CENTER, *tag, fid(10.5, FONT_SEMI), col([156, 162, 174]));
                    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() { app.navigate(Route::Clips); }
                }
                ui.add_space(m.margin);
            });
            ui.add_space(ROW_PAD_Y);
        });
    });
    paint_row_edge_fade_and_chevrons(ui, id, output.inner_rect, content_w, output.state.offset.x, hw + gap, m, true);
}

fn draw_collection_icon(painter: &Painter, c: egui::Pos2, kind: usize, color: Color32) {
    let fill = |pts: Vec<egui::Pos2>| {
        painter.add(egui::Shape::convex_polygon(pts, color, egui::Stroke::new(0.0_f32, Color32::TRANSPARENT)));
    };
    match kind {
        0 => {
            let mut pts = Vec::new();
            for i in 0..10 {
                let r = if i % 2 == 0 { 8.0 } else { 3.6 };
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                pts.push(egui::pos2(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            fill(pts);
        }
        1 => {
            fill(vec![egui::pos2(c.x - 7.0, c.y - 2.0), egui::pos2(c.x - 2.0, c.y - 7.0), egui::pos2(c.x + 7.0, c.y + 2.0), egui::pos2(c.x + 1.0, c.y + 8.0)]);
            painter.circle_filled(egui::pos2(c.x - 2.5, c.y - 2.5), 1.4, col([36, 40, 46]));
        }
        2 => {
            painter.rect_filled(Rect::from_center_size(c, egui::vec2(16.0, 10.0)), 5.0, color);
            painter.circle_filled(c + egui::vec2(-4.5, 1.5), 1.3, col([36, 40, 46]));
            painter.circle_filled(c + egui::vec2(4.0, -1.5), 1.3, col([36, 40, 46]));
        }
        3 => {
            painter.circle_stroke(c + egui::vec2(-1.0, 0.0), 4.8, egui::Stroke::new(1.8_f32, color));
            painter.line_segment([c + egui::vec2(-6.5, 1.5), c + egui::vec2(-6.5, 8.0)], egui::Stroke::new(1.8_f32, color));
            painter.line_segment([c + egui::vec2(4.5, 1.5), c + egui::vec2(4.5, 8.0)], egui::Stroke::new(1.8_f32, color));
            painter.line_segment([c + egui::vec2(4.0, -7.5), c + egui::vec2(8.0, -7.5)], egui::Stroke::new(1.8_f32, color));
            painter.line_segment([c + egui::vec2(6.0, -9.5), c + egui::vec2(6.0, -5.5)], egui::Stroke::new(1.8_f32, color));
        }
        4 => {
            fill(vec![egui::pos2(c.x - 8.0, c.y - 5.0), egui::pos2(c.x - 3.0, c.y - 7.0), egui::pos2(c.x - 3.0, c.y + 6.0), egui::pos2(c.x - 8.0, c.y + 8.0)]);
            fill(vec![egui::pos2(c.x - 2.0, c.y - 7.0), egui::pos2(c.x + 2.0, c.y - 5.0), egui::pos2(c.x + 2.0, c.y + 8.0), egui::pos2(c.x - 2.0, c.y + 6.0)]);
            fill(vec![egui::pos2(c.x + 3.0, c.y - 5.0), egui::pos2(c.x + 8.0, c.y - 7.0), egui::pos2(c.x + 8.0, c.y + 6.0), egui::pos2(c.x + 3.0, c.y + 8.0)]);
        }
        5 => {
            painter.rect_filled(Rect::from_center_size(c + egui::vec2(-2.0, 0.0), egui::vec2(12.0, 12.0)), 2.0, color);
            fill(vec![egui::pos2(c.x + 5.0, c.y - 4.0), egui::pos2(c.x + 10.0, c.y - 6.5), egui::pos2(c.x + 10.0, c.y + 6.5), egui::pos2(c.x + 5.0, c.y + 4.0)]);
            fill(vec![egui::pos2(c.x - 4.5, c.y - 3.5), egui::pos2(c.x + 0.5, c.y), egui::pos2(c.x - 4.5, c.y + 3.5)]);
        }
        6 => {
            for (dy, knob) in [(-5.0, -3.0), (0.0, 3.0), (5.0, -1.0)] {
                painter.line_segment([egui::pos2(c.x - 8.0, c.y + dy), egui::pos2(c.x + 8.0, c.y + dy)], egui::Stroke::new(1.8_f32, color));
                painter.circle_filled(egui::pos2(c.x + knob, c.y + dy), 2.3, color);
            }
        }
        7 => {
            fill(vec![egui::pos2(c.x, c.y - 8.0), egui::pos2(c.x + 8.0, c.y - 3.0), egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x - 8.0, c.y - 3.0)]);
            painter.line_segment([egui::pos2(c.x - 8.0, c.y + 2.5), egui::pos2(c.x, c.y + 7.5)], egui::Stroke::new(1.8_f32, color));
            painter.line_segment([egui::pos2(c.x, c.y + 7.5), egui::pos2(c.x + 8.0, c.y + 2.5)], egui::Stroke::new(1.8_f32, color));
        }
        _ => {
            painter.rect_filled(Rect::from_center_size(c + egui::vec2(-4.0, 0.0), egui::vec2(6.0, 13.0)), 1.5, color);
            painter.rect_filled(Rect::from_center_size(c + egui::vec2(3.0, 0.0), egui::vec2(6.0, 13.0)), 1.5, color);
        }
    }
}

fn draw_collection_tile(ui: &mut egui::Ui, label: &str, kind: usize, w: f32, h: f32, compact: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), Sense::click());
    let p = ui.painter().clone();
    let bg = if resp.hovered() { col([49, 53, 60]) } else { col([37, 40, 45]) };
    p.rect_filled(rect, 10.0, bg);
    let fs = if compact { 12.3 } else { 13.4 };
    let g = crate::ui::truncated_galley(&p, label, fid(fs, FONT_SEMI), Color32::WHITE, (w - 54.0).max(40.0));
    let total = 18.0 + 8.0 + g.size().x;
    let start = rect.center().x - total * 0.5;
    draw_collection_icon(&p, egui::pos2(start + 9.0, rect.center().y), kind, Color32::WHITE);
    p.galley(egui::pos2(start + 26.0, rect.center().y - g.size().y * 0.5), g, Color32::WHITE);
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn collections_grid(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    let cols = if m.inner_w < 360.0 { 1 } else if m.inner_w < 760.0 { 2 } else { 3 };
    let gap = 16.0;
    let tile_w = ((m.inner_w - gap * (cols as f32 - 1.0)) / cols as f32).floor().max(120.0);
    let tile_h = if m.compact { 44.0 } else { 48.0 };
    let row_gap = if m.compact { 10.0 } else { 14.0 };
    let mut clicked: Option<usize> = None;
    for (row_idx, chunk) in COLLECTIONS.chunks(cols).enumerate() {
        if row_idx > 0 { ui.add_space(row_gap); }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.add_space(m.margin);
            for (col, label) in chunk.iter().enumerate() {
                let idx = row_idx * cols + col;
                if col > 0 { ui.add_space(gap); }
                if draw_collection_tile(ui, label, idx, tile_w, tile_h, m.compact) { clicked = Some(idx); }
            }
            ui.add_space(m.margin);
        });
    }
    ui.add_space(row_gap);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.add_space(m.margin);
        if draw_collection_tile(ui, "Todos los juegos compatibles", 9, m.inner_w, tile_h, m.compact) { clicked = Some(9); }
        ui.add_space(m.margin);
    });
    if let Some(idx) = clicked {
        match idx {
            0 => { app.library_filter = LibraryFilter::Favorites; app.navigate(Route::Library); }
            1 => { app.library_filter = LibraryFilter::Installed; app.navigate(Route::Library); }
            3 | 4 => { app.navigate(Route::Maps); }
            5 => { app.navigate(Route::Clips); }
            2 | 6 | 9 => { app.library_filter = LibraryFilter::All; app.navigate(Route::Library); }
            _ => { app.navigate(Route::Architecture); }
        }
    }
}

// ─── Wand-style home sections ────────────────────────────────────────────────

const UPCOMING_IDS: [u32; 6] = [2272360, 5489350, 1657630, 2531310, 3378960, 2248760];

const PRO_FEATURES: [(&str, &str); 8] = [
    ("Sin límites de tiempo", "¡Los usuarios PRO pueden usar las personalizaciones todo lo que quieran! Sin más límites de tiempo de 2 horas."),
    ("Sin anuncios", "Disfruta de una experiencia 100 % sin anuncios en toda la aplicación."),
    ("Mods guardados", "Guarda tus mods para que estén habilitados cada vez que vuelvas a jugar."),
    ("Mods de precisión", "Ajusta valores exactos para mecánicas concretas con controles deslizantes y campos de entrada."),
    ("Votar juegos", "Los usuarios PRO pueden impulsar juegos e influir directamente en la hoja de ruta."),
    ("Aplicación Remote móvil", "Administra tus mods, explora mapas y consulta la Guía inteligente con un solo toque en el móvil."),
    ("Organización de mods", "Fija tus mods favoritos en la parte superior de la lista y organízalos en colecciones."),
    ("¡Y mucho más!", "Soporte prioritario, rol especial en Discord, temas personalizados y mucho más."),
];

const GENRES: [&str; 17] = [
    "Acción", "Aventura", "Casuales", "Lucha", "FPS", "Terror", "Indie", "Mundo abierto", "Plataforma",
    "Puzzles", "Carreras", "RPG", "Disparos", "Simulación", "Deportes", "Estrategia", "Supervivencia",
];

const FREE_TRENDING: [(&str, [u8; 3]); 8] = [
    ("Unnamed Space Idle", [52, 82, 140]),
    ("NIGHT-RUNNERS PROLOGUE", [128, 58, 150]),
    ("Revolution Idle", [150, 92, 42]),
    ("TBH: Task Bar Hero", [64, 112, 86]),
    ("Upload Labs", [52, 118, 132]),
    ("Nocturnal", [136, 54, 66]),
    ("Taimanin Squad", [112, 66, 140]),
    ("Vampire's Fall 2", [110, 46, 64]),
];

/// Wand-like pill button used under "Próximos juegos".
fn pill_button(ui: &mut egui::Ui, id: &str, label: &str, m: &HomeMetrics) -> bool {
    let painter = ui.painter().clone();
    let g = painter.layout_no_wrap(label.to_owned(), fid(12.4, FONT_SEMI), Color32::WHITE);
    let w = g.size().x + 30.0;
    let h = 32.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), Sense::click());
    let ht = hover_progress(ui.ctx(), ui.id().with(("home_pill_hover", id)), resp.hovered(), true);
    let bg = col([(44.0 + 20.0 * ht) as u8, (48.0 + 20.0 * ht) as u8, (55.0 + 20.0 * ht) as u8]);
    let _ = m;
    painter.rect_filled(rect, 16.0, bg);
    painter.rect_stroke(rect, 16.0, egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, (74.0 + 50.0 * ht) as u8)), egui::StrokeKind::Inside);
    painter.galley(egui::pos2(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5), g, Color32::WHITE);
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn upcoming_section(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    let sub = "Nuevos juegos y actualizaciones de juegos en los que estamos trabajando para permitir compatibilidad. ¡Impulsa tus favoritos para obtenerlos más rápido!";
    let font = fid(12.0, FONT_SEMI);
    let sub_col = col([176, 181, 190]);
    let mut clicked = false;
    let margin = m.margin;
    let inner_w = m.inner_w;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.add_space(margin);
        ui.vertical(|ui| {
            ui.set_max_width(inner_w);
            let galley = ui.painter().layout(sub.to_owned(), font.clone(), sub_col, inner_w.max(120.0));
            let h = galley.size().y;
            let (r, _) = ui.allocate_exact_size(egui::vec2(inner_w, h), Sense::hover());
            ui.painter().galley(r.min, galley, sub_col);
            ui.add_space(10.0);
            clicked = pill_button(ui, "upcoming_all", "Explorar todos los próximos", m);
        });
        ui.add_space(margin);
    });
    if clicked {
        app.navigate(Route::Queue);
    }
    ui.add_space(10.0);
    card_row(app, ui, "crox_home_row_upcoming", &UPCOMING_IDS, None, m);
}

fn pro_features_section(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    let cols: usize = if m.inner_w >= 860.0 { 3 } else if m.inner_w >= 520.0 { 2 } else { 1 };
    let gap = 14.0;
    let cw = ((m.inner_w - gap * (cols as f32 - 1.0)) / cols as f32).floor().max(160.0);
    let ch = if m.compact { 112.0 } else { 118.0 };
    let margin = m.margin;
    let mut chosen: Option<usize> = None;
    let rows = (PRO_FEATURES.len() + cols - 1) / cols;
    for row in 0..rows {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.add_space(margin);
            for c in 0..cols {
                let idx = row * cols + c;
                if idx >= PRO_FEATURES.len() { break; }
                if c > 0 { ui.add_space(gap); }
                if pro_feature_card(ui, idx, cw, ch) { chosen = Some(idx); }
            }
            ui.add_space(margin);
        });
        if row + 1 < rows { ui.add_space(gap); }
    }
    if let Some(idx) = chosen {
        if idx == 5 {
            app.show_remote_pro_card = true;
        } else {
            app.show_pro_modal = true;
        }
    }
}

fn pro_feature_card(ui: &mut egui::Ui, idx: usize, w: f32, h: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), Sense::click());
    let painter = ui.painter().clone();
    let ht = hover_progress(ui.ctx(), resp.id.with("hpro"), resp.hovered(), true);
    let bg = col([(32.0 + 12.0 * ht) as u8, (36.0 + 12.0 * ht) as u8, (42.0 + 13.0 * ht) as u8]);
    painter.rect_filled(rect, 12.0, bg);
    painter.rect_stroke(rect, 12.0, egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, (20.0 + 40.0 * ht) as u8)), egui::StrokeKind::Inside);
    // Accent bar on the left edge (PRO cyan->blue feel per card index).
    let accent = if idx % 3 == 0 { col([122, 239, 244]) } else if idx % 3 == 1 { col([144, 160, 255]) } else { col([198, 255, 255]) };
    painter.rect_filled(Rect::from_min_size(egui::pos2(rect.left() + 14.0, rect.top() + 15.0), egui::vec2(16.0, 3.0)), 1.5, accent);
    let (title, body) = PRO_FEATURES[idx];
    let title_g = crate::ui::truncated_galley(&painter, title, fid(13.4, FONT_BOLD), Color32::WHITE, w - 32.0);
    let ty = rect.top() + 25.0;
    painter.galley(egui::pos2(rect.left() + 16.0, ty), title_g.clone(), Color32::WHITE);
    let body_y = ty + title_g.size().y + 5.0;
    let body_h = (rect.bottom() - 10.0 - body_y).max(10.0);
    let body_g = painter.layout(body.to_owned(), fid(10.8, FONT_SEMI), col([176, 181, 190]), (w - 32.0).max(60.0));
    let clipped = painter.with_clip_rect(Rect::from_min_max(egui::pos2(rect.left() + 15.0, body_y), egui::pos2(rect.right() - 15.0, body_y + body_h + 1.0)));
    clipped.galley(egui::pos2(rect.left() + 16.0, body_y), body_g, col([176, 181, 190]));
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn draw_platform_icon(painter: &Painter, c: egui::Pos2, idx: usize, color: Color32) {
    let stroke = egui::Stroke::new(1.7_f32, color);
    match idx {
        0 => {
            // Steam: linked pivot circles.
            painter.circle_stroke(c + egui::vec2(-4.5, 2.5), 3.4, stroke);
            painter.circle_filled(c + egui::vec2(3.5, -3.0), 3.0, color);
            painter.line_segment([c + egui::vec2(-2.0, 1.0), c + egui::vec2(1.5, -2.0)], stroke);
            painter.circle_filled(c + egui::vec2(-4.5, 2.5), 1.2, color);
        }
        1 => {
            // XBOX: sphere with X.
            painter.circle_stroke(c, 8.0, stroke);
            painter.line_segment([c + egui::vec2(-4.0, -4.6), c + egui::vec2(3.4, 4.2)], stroke);
            painter.line_segment([c + egui::vec2(4.0, -4.6), c + egui::vec2(-3.4, 4.2)], stroke);
        }
        2 => {
            // GOG: rounded badge with G.
            let r = Rect::from_center_size(c, egui::vec2(17.0, 15.0));
            painter.rect_stroke(r, 4.0, stroke, egui::StrokeKind::Inside);
            painter.text(c + egui::vec2(0.3, -0.2), Align2::CENTER_CENTER, "G", fid(9.4, FONT_BOLD), color);
        }
        _ => {
            // Epic Games: shield-like rounded rect with E.
            let r = Rect::from_center_size(c + egui::vec2(0.0, 0.5), egui::vec2(14.0, 16.0));
            painter.rect_filled(r, 3.0, color);
            painter.text(c + egui::vec2(0.2, 0.0), Align2::CENTER_CENTER, "E", fid(9.6, FONT_BOLD), col([32, 36, 42]));
        }
    }
}

fn platforms_section(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    const PLATFORMS: [&str; 4] = ["Steam", "XBOX", "GOG", "Epic Games"];
    let cols: usize = if m.inner_w < 430.0 { 2 } else { 4 };
    let gap = 12.0;
    let tw = ((m.inner_w - gap * (cols as f32 - 1.0)) / cols as f32).floor().max(96.0);
    let th = if m.compact { 44.0 } else { 50.0 };
    let margin = m.margin;
    let mut chosen: Option<usize> = None;
    let rows = (PLATFORMS.len() + cols - 1) / cols;
    for row in 0..rows {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.add_space(margin);
            for c in 0..cols {
                let idx = row * cols + c;
                if idx >= PLATFORMS.len() { break; }
                if c > 0 { ui.add_space(gap); }
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(tw, th), Sense::click());
                let painter = ui.painter().clone();
                let ht = hover_progress(ui.ctx(), resp.id.with("hplat"), resp.hovered(), true);
                let bg = col([(37.0 + 15.0 * ht) as u8, (41.0 + 16.0 * ht) as u8, (47.0 + 18.0 * ht) as u8]);
                painter.rect_filled(rect, 10.0, bg);
                painter.rect_stroke(rect, 10.0, egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, (16.0 + 40.0 * ht) as u8)), egui::StrokeKind::Inside);
                draw_platform_icon(&painter, egui::pos2(rect.left() + 24.0, rect.center().y), idx, Color32::from_rgb(236, 238, 242));
                painter.text(egui::pos2(rect.left() + 42.0, rect.center().y + 0.3), Align2::LEFT_CENTER, PLATFORMS[idx], fid(12.6, FONT_SEMI), Color32::from_rgb(236, 238, 242));
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    chosen = Some(idx);
                }
            }
            ui.add_space(margin);
        });
        if row + 1 < rows { ui.add_space(gap); }
    }
    if let Some(idx) = chosen {
        app.library_search = match idx { 0 => "Steam", 1 => "xbox", 2 => "GOG", _ => "Epic" }.to_string();
        app.library_filter = LibraryFilter::All;
        app.navigate(Route::Library);
    }
}

fn genre_chips(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    let gap = 8.0_f32;
    let chip_h = 30.0_f32;
    let row_gap = 8.0_f32;
    let painter = ui.painter().clone();
    let font = fid(12.4, FONT_SEMI);
    let mut lines: Vec<Vec<(&str, f32)>> = Vec::new();
    let mut cur: Vec<(&str, f32)> = Vec::new();
    let mut x = 0.0_f32;
    for g in GENRES {
        let tw = painter.layout_no_wrap(g.to_owned(), font.clone(), Color32::WHITE).size().x;
        let w = tw + 28.0;
        if x > 0.0 && x + w > m.inner_w {
            lines.push(cur);
            cur = Vec::new();
            x = 0.0;
        }
        cur.push((g, w));
        x += w + gap;
    }
    if !cur.is_empty() { lines.push(cur); }
    let total_h = lines.len() as f32 * chip_h + lines.len().saturating_sub(1) as f32 * row_gap;
    let (area, _) = ui.allocate_exact_size(egui::vec2(m.viewport_w, total_h), Sense::hover());
    let mut chosen: Option<&str> = None;
    let mut yy = area.top();
    for line in &lines {
        let mut xx = area.left() + m.margin;
        for (label, w) in line {
            let r = Rect::from_min_size(egui::pos2(xx, yy), egui::vec2(*w, chip_h));
            let resp = ui.interact(r, ui.id().with(("home_genre_chip", *label)), Sense::click());
            let bg = if resp.hovered() { col([78, 82, 90]) } else { col([50, 54, 61]) };
            painter.rect_filled(r, 15.0, bg);
            painter.text(r.center() + egui::vec2(0.0, 0.3), Align2::CENTER_CENTER, *label, font.clone(), Color32::from_rgb(236, 238, 242));
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                chosen = Some(*label);
            }
            xx += w + gap;
        }
        yy += chip_h + row_gap;
    }
    if let Some(label) = chosen {
        app.library_search = label.to_string();
        app.library_filter = LibraryFilter::All;
        app.navigate(Route::Library);
    }
}

fn free_trending_row(app: &mut CroxApp, ui: &mut egui::Ui, m: &HomeMetrics) {
    let id = "crox_home_row_free";
    let tw = m.card_w.max(160.0);
    let th = m.card_h;
    let gap = CARD_GAP;
    let content_w = m.margin * 2.0 + tw * FREE_TRENDING.len() as f32 + gap * (FREE_TRENDING.len().saturating_sub(1) as f32);
    let mut scroll = egui::ScrollArea::horizontal()
        .id_salt(id)
        .max_width(m.viewport_w)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .drag_to_scroll(true)
        .auto_shrink([false, true]);
    if let Some(target) = ui.ctx().data_mut(|d| d.remove_temp::<f32>(row_scroll_target_id(id))) {
        scroll = scroll.horizontal_scroll_offset(target);
    }
    let mut chosen: Option<&str> = None;
    let output = scroll.show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.vertical(|ui| {
            ui.add_space(ROW_PAD_Y);
            ui.horizontal(|ui| {
                ui.add_space(m.margin);
                for (i, (title, rgb)) in FREE_TRENDING.iter().enumerate() {
                    if i > 0 { ui.add_space(gap); }
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(tw, th), Sense::click());
                    let painter = ui.painter().clone();
                    let ht = hover_progress(ui.ctx(), resp.id.with("h"), resp.hovered(), true);
                    let vr = hover_rect(rect, ht, 3.0, 0.016);
                    let radius = (th * 0.106).clamp(8.0, 10.0);
                    painter.rect_filled(vr, radius, col(*rgb));
                    // Subtle diagonal sheen so the locally generated covers are not flat.
                    painter.rect_filled(Rect::from_min_max(egui::pos2(vr.left(), vr.top()), egui::pos2(vr.right(), vr.top() + vr.height() * 0.52)), radius, col([(rgb[0] as u16 * 5 / 4).min(255) as u8, (rgb[1] as u16 * 5 / 4).min(255) as u8, (rgb[2] as u16 * 5 / 4).min(255) as u8]));
                    let initial = title.chars().next().unwrap_or('?').to_uppercase().collect::<String>();
                    painter.text(egui::pos2(vr.left() + 16.0, vr.top() + 12.0), Align2::LEFT_TOP, initial, fid(30.0, FONT_EXTRA), Color32::from_rgba_unmultiplied(255, 255, 255, 96));
                    let badge_w = 44.0;
                    let badge = Rect::from_min_size(egui::pos2(vr.right() - badge_w - 8.0, vr.top() + 8.0), egui::vec2(badge_w, 18.0));
                    painter.rect_filled(badge, 4.0, col([122, 239, 244]));
                    painter.text(badge.center() + egui::vec2(0.0, -0.2), Align2::CENTER_CENTER, "GRATIS", fid(9.0, FONT_BOLD), col([8, 28, 30]));
                    let tg = crate::ui::truncated_galley(&painter, title, fid(12.0, FONT_SEMI), Color32::WHITE, (vr.width() - 24.0).max(40.0));
                    painter.galley(egui::pos2(vr.left() + 12.0, vr.bottom() - tg.size().y - 9.0), tg, Color32::WHITE);
                    if ht > 0.01 {
                        painter.rect_filled(vr, radius, Color32::from_white_alpha((12.0 * ht) as u8));
                        painter.rect_stroke(vr, radius, egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, (70.0 * ht) as u8)), egui::StrokeKind::Inside);
                    }
                    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        chosen = Some(*title);
                    }
                }
                ui.add_space(m.margin);
            });
            ui.add_space(ROW_PAD_Y);
        });
    });
    paint_row_edge_fade_and_chevrons(ui, id, output.inner_rect, content_w, output.state.offset.x, (tw + gap) * 2.0, m, true);
    if let Some(title) = chosen {
        app.notify(format!("«{}» aún no está disponible en Crox.", title), false);
    }
}

pub fn title_for_appid(app_id: u32) -> &'static str {
    match app_id {
        4115450 => "Phantom Blade Zero",
        1091500 => "Cyberpunk 2077",
        2272360 => "Warhammer 40,000: Dawn of War IV",
        2050650 => "Resident Evil 4",
        3764200 => "Resident Evil Requiem",
        2531310 => "The Last of Us Part II Remastered",
        3378960 => "Lost Soul Aside",
        287290 => "Resident Evil Revelations 2",
        2373990 => "Solo Leveling: ARISE OVERDRIVE",
        2246340 => "Monster Hunter Wilds",
        2515020 => "FINAL FANTASY XVI",
        2651280 => "Marvel's Spider-Man 2",
        1196590 => "Resident Evil Village",
        2909400 => "FINAL FANTASY VII REBIRTH",
        1030840 => "Mafia: Definitive Edition",
        1817190 => "Marvel's Spider-Man: Miles Morales",
        394360 => "Hearts of Iron IV",
        1623730 => "Palworld",
        1245620 => "ELDEN RING",
        739630 => "Phasmophobia",
        2622380 => "ELDEN RING NIGHTREIGN",
        3164330 => "Infinity Nikki",
        1272320 => "Diplomacy is Not an Option",
        1657630 => "Slime Rancher 2",
        5489350 => "Galaxy Unwritten",
        2248760 => "Car For Sale Simulator",
        1304930 => "The Outlast Trials",
        _ => "Juego de Steam",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::layout_profile;

    #[test]
    fn curated_home_matches_reference_capture() {
        assert_eq!(MY_GAMES.len(), 13);
        assert_eq!(POPULAR.len(), 6);
        assert_eq!(RECENT.len(), 6);
        assert_eq!(HERO_APIDS.len(), HERO_TITLES.len());
        assert_eq!(HERO_BADGES.len(), HERO_APIDS.len());
        assert_eq!(title_for_appid(4115450), "Phantom Blade Zero");
        assert_eq!(title_for_appid(1091500), "Cyberpunk 2077");
        assert_eq!(title_for_appid(1817190), "Marvel's Spider-Man: Miles Morales");
        let mut ids = MY_GAMES.to_vec();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 13);
    }

    #[test]
    fn carousel_step_selects_each_hero_card() {
        let step = HERO_W + HERO_GAP;
        for (i, _) in HERO_APIDS.iter().enumerate() {
            let offset = i as f32 * step;
            let selected = ((offset + step * 0.5) / step).floor() as usize;
            assert_eq!(selected, i);
        }
    }

    #[test]
    fn responsive_metrics_reflow_for_common_window_sizes() {
        let widths = [1600.0_f32, 1440.0, 1280.0, 1024.0, 820.0, 640.0, 480.0, 360.0];
        for w in widths {
            let p = layout_profile(w, 825.0);
            let avail = w - p.sidebar_w;
            let margin = p.margin_x;
            let inner = avail - margin * 2.0;
            let hero_w = if p.full_right { HERO_W } else if p.compact { if inner < 560.0 { inner } else { ((inner - 16.0) / 2.0).clamp(300.0, 420.0) } } else { ((inner - 16.0) / 2.0).clamp(360.0, HERO_W) };
            let card_w = if inner < 430.0 { ((inner - 16.0) / 2.0).max(118.0) } else { 198.0 };
            assert!(hero_w >= 118.0, "hero collapsed at {w}px: {hero_w}");
            assert!(card_w >= 118.0, "cards collapsed at {w}px: {card_w}");
            assert!(margin + hero_w <= avail + 1.0 || p.compact, "hero overflows margins at {w}px");
        }
        let wide = layout_profile(1440.0, 825.0);
        assert_eq!((wide.sidebar_w, wide.margin_x), (260.0, 25.0));
        assert!(layout_profile(900.0, 700.0).compact);
        assert_eq!(layout_profile(900.0, 700.0).sidebar_w, 76.0);
        assert!(!layout_profile(1200.0, 800.0).full_right);
        assert_eq!(layout_profile(1200.0, 800.0).sidebar_w, 224.0);
    }
}
