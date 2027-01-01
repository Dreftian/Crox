use crox_core::i18n::tr;
use crox_core::model::Language;
use crox_core::theme::ThemePalette;
use egui::{Align2, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};

use crate::app::CroxApp;
use crate::ui::{card, col, fid, FONT_BOLD, FONT_SEMI, FONT_UI};

fn ellipsize(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars { s.to_string() } else { format!("{}…", s.chars().take(max_chars.saturating_sub(1)).collect::<String>()) }
}

fn today_key() -> i64 { chrono::Utc::now().timestamp() / 86_400 }

fn format_count(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push('.'); }
        out.push(ch);
    }
    out
}

fn lerp_rgba(a: [u8; 4], b: [u8; 4], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(
        ch(a[0], b[0]),
        ch(a[1], b[1]),
        ch(a[2], b[2]),
        ch(a[3], b[3]),
    )
}

fn rounded_gradient_corners(
    p: &egui::Painter,
    rect: Rect,
    radii: [f32; 4],
    color_at: impl Fn(Pos2) -> Color32,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 { return; }
    let max_r = (rect.width().min(rect.height()) * 0.5).max(0.0);
    let [nw, ne, se, sw] = radii.map(|r| r.clamp(0.0, max_r));
    let segs = 10usize;
    let mut ring: Vec<Pos2> = Vec::with_capacity(4 * (segs + 1));
    let corners = [
        (Pos2::new(rect.right() - ne, rect.top() + ne), ne, -std::f32::consts::FRAC_PI_2, 0.0),
        (Pos2::new(rect.right() - se, rect.bottom() - se), se, 0.0, std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.left() + sw, rect.bottom() - sw), sw, std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(rect.left() + nw, rect.top() + nw), nw, std::f32::consts::PI, 3.0 * std::f32::consts::FRAC_PI_2),
    ];
    for (c, r, a0, a1) in corners {
        if r <= 0.5 {
            ring.push(c);
        } else {
            for i in 0..=segs {
                let a = a0 + (a1 - a0) * (i as f32 / segs as f32);
                ring.push(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r));
            }
        }
    }
    if ring.len() < 3 { return; }
    let mut mesh = egui::Mesh::default();
    let center = rect.center();
    mesh.colored_vertex(center, color_at(center));
    for &pt in &ring {
        mesh.colored_vertex(pt, color_at(pt));
    }
    let n = ring.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(egui::Shape::mesh(mesh));
}

fn rounded_vgrad(p: &egui::Painter, rect: Rect, radii: [f32; 4], top: [u8; 4], bottom: [u8; 4]) {
    let h = rect.height().max(1.0);
    rounded_gradient_corners(p, rect, radii, |pt| lerp_rgba(top, bottom, (pt.y - rect.top()) / h));
}

fn rounded_hgrad(p: &egui::Painter, rect: Rect, radii: [f32; 4], left: [u8; 4], right: [u8; 4]) {
    let w = rect.width().max(1.0);
    rounded_gradient_corners(p, rect, radii, |pt| lerp_rgba(left, right, (pt.x - rect.left()) / w));
}

fn draw_rocket(ui: &egui::Ui, center: Pos2, scale: f32) {
    let p = ui.painter();
    let s = scale;
    let body = Color32::from_rgba_unmultiplied(196, 205, 255, 105);
    let edge = Color32::from_rgba_unmultiplied(235, 240, 255, 150);
    let pts = vec![center + Vec2::new(0.0, -74.0 * s), center + Vec2::new(24.0 * s, -8.0 * s), center + Vec2::new(20.0 * s, 42.0 * s), center + Vec2::new(-20.0 * s, 42.0 * s), center + Vec2::new(-24.0 * s, -8.0 * s)];
    p.add(egui::Shape::convex_polygon(pts, body, Stroke::new(2.0_f32, edge)));
    // fins
    p.add(egui::Shape::convex_polygon(vec![center + Vec2::new(-23.0 * s, 10.0 * s), center + Vec2::new(-52.0 * s, 52.0 * s), center + Vec2::new(-20.0 * s, 42.0 * s)], body, Stroke::new(2.0_f32, edge)));
    p.add(egui::Shape::convex_polygon(vec![center + Vec2::new(23.0 * s, 10.0 * s), center + Vec2::new(52.0 * s, 52.0 * s), center + Vec2::new(20.0 * s, 42.0 * s)], body, Stroke::new(2.0_f32, edge)));
    // window
    p.circle_filled(center + Vec2::new(0.0, -22.0 * s), 12.0 * s, Color32::from_rgba_unmultiplied(140, 186, 255, 190));
    p.circle_stroke(center + Vec2::new(0.0, -22.0 * s), 12.0 * s, Stroke::new(2.0_f32, edge));
    // exhaust
    for i in 0..3 {
        let off = i as f32 * 10.0;
        p.add(egui::Shape::convex_polygon(vec![center + Vec2::new(-12.0 * s + off, 42.0 * s), center + Vec2::new(-4.0 * s + off, 86.0 * s + off), center + Vec2::new(4.0 * s + off, 42.0 * s)], Color32::from_rgba_unmultiplied(160, 190, 255, 80 - i as u8 * 18), Stroke::NONE));
    }
}

fn draw_boost_button(ui: &mut egui::Ui, rect: Rect, voted: bool, compact: bool) -> bool {
    let label = if voted { tr(Language::Es, "Votado ✓", "Voted ✓") } else { "» Boost" };
    let btn = egui::Button::new(RichText::new(label).font(fid(if compact { 10.8 } else { 12.0 }, FONT_BOLD)).color(if voted { Color32::from_rgb(210, 214, 230) } else { Color32::from_rgb(24, 16, 42) }))
        .fill(if voted { Color32::from_rgba_unmultiplied(255, 255, 255, 22) } else { Color32::from_rgb(245, 242, 255) })
        .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, if voted { 28 } else { 80 })))
        .corner_radius(CornerRadius::same(16)).min_size(Vec2::new(if compact { 82.0 } else { 100.0 }, if compact { 28.0 } else { 32.0 }));
    ui.put(rect, btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !voted
}

fn draw_featured(ui: &mut egui::Ui, app: &CroxApp, _p: &ThemePalette, lang: Language, idx: usize, rank: usize, w: f32, h: f32) -> bool {
    let item = &app.state.queue[idx];
    let voted = app.pulse_voted.contains(&item.id);
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let painter = ui.painter().clone();
    let rad = if rank == 1 { 14.0 } else { 12.0 };
    if let Some(tid) = app.art.pulse_bg(idx) {
        egui::Image::new(egui::load::SizedTexture::new(tid, r.size())).fit_to_exact_size(r.size()).corner_radius(CornerRadius::same(rad as u8)).paint_at(ui, r);
    } else {
        rounded_hgrad(&painter, r, [rad; 4], [46, 28, 82, 255], [85, 54, 148, 255]);
    }
    // Smooth full-card readability scrims (no hard horizontal cut across card art).
    if rank == 1 {
        rounded_vgrad(&painter, r, [rad; 4], [12, 8, 24, 68], [8, 6, 18, 232]);
        rounded_hgrad(&painter, r, [rad; 4], [10, 7, 22, 168], [12, 8, 24, 58]);
    } else {
        rounded_vgrad(&painter, r, [rad; 4], [12, 8, 24, 46], [8, 6, 18, 222]);
        rounded_hgrad(&painter, r, [rad; 4], [10, 7, 22, 108], [12, 8, 24, 24]);
    }
    painter.rect_stroke(r, rad, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 38)), StrokeKind::Inside);
    let rank_size = if rank == 1 { 38.0 } else { 28.0 };
    let rank_pos = r.left_top() + Vec2::new(16.0, if rank == 1 { 8.0 } else { 10.0 });
    painter.text(rank_pos, Align2::LEFT_TOP, format!("{rank}"), FontId::proportional(rank_size), Color32::from_white_alpha(235));
    // title & meta bottom-left
    let title_size = if rank == 1 { 22.0 } else { 15.5 };
    let title = ellipsize(&item.title, ((w - 36.0).max(80.0) / (title_size * 0.56)) as usize);
    let title_pos = Pos2::new(r.left() + 16.0, r.bottom() - if rank == 1 { 74.0 } else { 66.0 });
    painter.text(title_pos, Align2::LEFT_BOTTOM, title, FontId::proportional(title_size), Color32::WHITE);
    let kind = tr(lang, &item.kind_es, &item.kind_en);
    let meta = format!("{}  ·  {}  ·  {}", item.platform, kind, item.creator);
    painter.text(Pos2::new(r.left() + 16.0, r.bottom() - if rank == 1 { 48.0 } else { 44.0 }), Align2::LEFT_BOTTOM, ellipsize(&meta, ((w - 36.0).max(80.0) / 6.0) as usize), FontId::proportional(11.0), Color32::from_white_alpha(214));
    let btn_w = if rank == 1 { 106.0 } else { 86.0 };
    let btn_r = Rect::from_min_size(Pos2::new(r.left() + 16.0, r.bottom() - if rank == 1 { 40.0 } else { 36.0 }), Vec2::new(btn_w, if rank == 1 { 30.0 } else { 26.0 }));
    // Boost count pill bottom-right (keeps upper game art/logos unobstructed).
    let count_label = format!("⚡ {} Boost", format_count(item.boosts));
    let pill_w = (count_label.chars().count() as f32 * 6.2 + 22.0).min(w - 100.0);
    let pill = if w >= 260.0 {
        Rect::from_min_size(Pos2::new(r.right() - pill_w - 14.0, btn_r.center().y - 12.0), Vec2::new(pill_w, 24.0))
    } else {
        Rect::from_min_size(r.right_top() + Vec2::new(-pill_w - 12.0, 12.0), Vec2::new(pill_w, 24.0))
    };
    painter.rect(pill, 12.0, Color32::from_rgba_unmultiplied(14, 10, 24, 228), Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(250, 226, 130, 110)), StrokeKind::Inside);
    painter.text(pill.center(), Align2::CENTER_CENTER, ellipsize(&count_label, ((pill_w - 14.0) / 6.2) as usize), FontId::proportional(10.5), Color32::from_rgb(250, 226, 130));
    draw_boost_button(ui, btn_r, voted, rank != 1)
}

fn draw_queue_row(ui: &mut egui::Ui, app: &CroxApp, p: &ThemePalette, lang: Language, idx: usize, rank: usize) -> bool {
    let item = &app.state.queue[idx];
    let voted = app.pulse_voted.contains(&item.id);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 64.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(r, 13.0, col(p.surface));
    painter.rect_stroke(r, 13.0, Stroke::new(1.0_f32, col(p.border)), StrokeKind::Inside);
    painter.text(Pos2::new(r.left() + 22.0, r.center().y), Align2::CENTER_CENTER, format!("{rank}"), FontId::proportional(15.0), col(p.text_muted));
    let thumb = Rect::from_min_size(Pos2::new(r.left() + 46.0, r.top() + 10.0), Vec2::new(66.0, 44.0));
    if let Some(tid) = app.art.pulse_bg(idx) {
        egui::Image::new(egui::load::SizedTexture::new(tid, thumb.size())).fit_to_exact_size(thumb.size()).corner_radius(CornerRadius::same(8)).paint_at(ui, thumb);
    } else { painter.rect_filled(thumb, 8.0, col(p.surface_alt)); }
    let title_max = ((r.width() - 380.0).max(100.0) / 6.8) as usize;
    painter.text(Pos2::new(r.left() + 126.0, r.top() + 24.0), Align2::LEFT_CENTER, ellipsize(&item.title, title_max), FontId::proportional(14.0), col(p.text_primary));
    let kind = tr(lang, &item.kind_es, &item.kind_en);
    painter.text(Pos2::new(r.left() + 126.0, r.top() + 43.0), Align2::LEFT_CENTER, format!("{}  ·  {}  ·  {}", item.platform, kind, item.creator), FontId::proportional(10.6), col(p.text_muted));
    let boost_label = format!("⚡ {} Boost", format_count(item.boosts));
    let chip_w = (boost_label.chars().count() as f32 * 6.2 + 20.0).min(150.0);
    let chip = Rect::from_min_size(Pos2::new(r.right() - 78.0 - chip_w - 12.0, r.center().y - 13.0), Vec2::new(chip_w, 26.0));
    painter.rect_filled(chip, 13.0, col(p.surface_alt));
    painter.text(chip.center(), Align2::CENTER_CENTER, boost_label, FontId::proportional(11.0), col(p.text_primary));
    let br = Rect::from_center_size(Pos2::new(r.right() - 34.0, r.center().y), Vec2::new(34.0, 34.0));
    let bresp = ui.allocate_rect(br, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    painter.circle_filled(br.center(), 17.0, col(p.surface_alt));
    painter.circle_stroke(br.center(), 17.0, Stroke::new(1.0_f32, col(p.border)));
    painter.text(br.center(), Align2::CENTER_CENTER, if voted { "✓" } else { "»" }, FontId::proportional(18.0), col(p.text_primary));
    bresp.clicked() && !voted
}

fn side_panel(ui: &mut egui::Ui, fill: Color32, stroke: Color32, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new().fill(fill).stroke(Stroke::new(1.0_f32, stroke)).corner_radius(CornerRadius::same(16)).inner_margin(egui::Margin::same(16)).show(ui, |ui| {
        ui.set_width((width - 32.0).max(160.0));
        add(ui);
    });
}

fn paint_gamepad(p: &egui::Painter, c: Pos2, color: Color32) {
    let r = Rect::from_min_size(Pos2::new(c.x - 8.0, c.y - 4.5), Vec2::new(16.0, 9.5));
    p.rect_filled(r, 4.5, color);
    // Grip bumps
    p.circle_filled(Pos2::new(c.x - 6.0, c.y + 3.0), 3.0, color);
    p.circle_filled(Pos2::new(c.x + 6.0, c.y + 3.0), 3.0, color);
    // D-pad + buttons cut out with dark colour
    let dark = Color32::from_rgb(28, 17, 46);
    p.line_segment([Pos2::new(c.x - 5.0, c.y - 0.5), Pos2::new(c.x - 1.6, c.y - 0.5)], Stroke::new(1.3_f32, dark));
    p.line_segment([Pos2::new(c.x - 3.3, c.y - 2.2), Pos2::new(c.x - 3.3, c.y + 1.2)], Stroke::new(1.3_f32, dark));
    p.circle_filled(Pos2::new(c.x + 3.2, c.y - 1.0), 1.1, dark);
    p.circle_filled(Pos2::new(c.x + 5.2, c.y + 0.9), 1.1, dark);
}

fn paint_bulb(p: &egui::Painter, c: Pos2, color: Color32) {
    p.circle_filled(Pos2::new(c.x, c.y - 2.2), 4.6, color);
    p.rect_filled(Rect::from_min_size(Pos2::new(c.x - 2.4, c.y + 1.8), Vec2::new(4.8, 3.6)), 1.2, color);
    p.line_segment([Pos2::new(c.x - 1.8, c.y + 6.2), Pos2::new(c.x + 1.8, c.y + 6.2)], Stroke::new(1.2_f32, color));
    // Highlight notch
    p.circle_filled(Pos2::new(c.x - 1.6, c.y - 3.4), 1.1, Color32::from_rgba_unmultiplied(28, 17, 46, 150));
}

fn paint_calendar(p: &egui::Painter, c: Pos2, color: Color32) {
    let r = Rect::from_min_size(Pos2::new(c.x - 5.5, c.y - 5.0), Vec2::new(11.0, 10.0));
    p.rect_stroke(r, 2.0, Stroke::new(1.2_f32, color), StrokeKind::Inside);
    p.line_segment([Pos2::new(c.x - 5.5, c.y - 1.6), Pos2::new(c.x + 5.5, c.y - 1.6)], Stroke::new(1.1_f32, color));
    p.line_segment([Pos2::new(c.x - 3.0, c.y - 6.6), Pos2::new(c.x - 3.0, c.y - 4.0)], Stroke::new(1.2_f32, color));
    p.line_segment([Pos2::new(c.x + 3.0, c.y - 6.6), Pos2::new(c.x + 3.0, c.y - 4.0)], Stroke::new(1.2_f32, color));
    p.circle_filled(Pos2::new(c.x - 2.4, c.y + 2.0), 1.0, color);
    p.circle_filled(Pos2::new(c.x + 0.2, c.y + 2.0), 1.0, color);
}

fn paint_flame(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    // Stylised flame: outer teardrop and inner highlight.
    let pts = vec![
        c + Vec2::new(0.0, -7.0 * s),
        c + Vec2::new(3.6 * s, -2.0 * s),
        c + Vec2::new(4.6 * s, 2.6 * s),
        c + Vec2::new(2.6 * s, 6.2 * s),
        c + Vec2::new(0.0, 7.4 * s),
        c + Vec2::new(-2.6 * s, 6.2 * s),
        c + Vec2::new(-4.6 * s, 2.6 * s),
        c + Vec2::new(-3.0 * s, -1.4 * s),
        c + Vec2::new(-1.2 * s, -3.4 * s),
        c + Vec2::new(-0.6 * s, -0.6 * s),
        c + Vec2::new(0.6 * s, -1.6 * s),
    ];
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
    p.circle_filled(c + Vec2::new(0.0, 3.4 * s), 2.2 * s, Color32::from_rgba_unmultiplied(255, 236, 250, 190));
}

fn pulse_segmented_bar(ui: &mut egui::Ui, app: &mut CroxApp, lang: Language, max_w: f32) {
    let font = fid(11.8, FONT_SEMI);
    let labels = [
        tr(lang, "Juegos", "Games"),
        tr(lang, "Ideas", "Ideas"),
        tr(lang, "Más votados", "Most voted"),
        tr(lang, "Próximamente", "Upcoming"),
        tr(lang, "Tus votos", "Your votes"),
        tr(lang, "Actualizado recientemente", "Recently updated"),
    ];
    let widths: Vec<f32> = labels.iter().enumerate().map(|(i, l)| {
        let tw = ui.painter().layout_no_wrap(l.to_string(), font.clone(), Color32::WHITE).size().x;
        if i < 2 { 10.0 + 15.0 + 6.0 + tw + 12.0 } else { tw + 22.0 }
    }).collect();
    let divider_w = 13.0_f32;
    let tabs_w: f32 = widths[..2].iter().sum::<f32>();
    let filters_w: f32 = widths[2..].iter().sum::<f32>();
    let one_row = tabs_w + divider_w + filters_w + 12.0 <= max_w;
    let bar_w = if one_row { tabs_w + divider_w + filters_w + 12.0 } else { (tabs_w + 12.0).max(filters_w + 12.0) };
    let total_h = if one_row { 36.0 } else { 36.0 + 8.0 + 36.0 };
    let (bar, _) = ui.allocate_exact_size(Vec2::new(bar_w, total_h), Sense::hover());
    let p = ui.painter().clone();
    let ptr = ui.ctx().pointer_latest_pos();
    let click = ui.ctx().input(|i| i.pointer.primary_clicked());
    let capsule_fill = Color32::from_rgba_unmultiplied(24, 14, 40, 208);
    let capsule_stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 30));
    let tab_active = Color32::from_rgb(126, 70, 208);
    let filter_active = Color32::from_rgba_unmultiplied(255, 255, 255, 46);
    let tabs_rect = Rect::from_min_size(bar.min, Vec2::new(if one_row { tabs_w + divider_w } else { tabs_w } + 12.0, 36.0));
    p.rect(tabs_rect, 18.0, capsule_fill, capsule_stroke, StrokeKind::Inside);
    let mut x = tabs_rect.left() + 6.0;
    for i in 0..2 {
        let seg = Rect::from_min_size(Pos2::new(x, tabs_rect.top() + 4.0), Vec2::new(widths[i], 28.0));
        let active = app.pulse_tab == i as u8;
        if active { p.rect_filled(seg, 14.0, tab_active); }
        let ic = Pos2::new(seg.left() + 10.0 + 7.5, seg.center().y - 0.5);
        if i == 0 { paint_gamepad(&p, ic, Color32::WHITE); } else { paint_bulb(&p, ic, Color32::WHITE); }
        p.text(Pos2::new(seg.left() + 31.0, seg.center().y), Align2::LEFT_CENTER, labels[i], font.clone(), if active { Color32::WHITE } else { Color32::from_white_alpha(225) });
        if click && ptr.map(|q| seg.contains(q)).unwrap_or(false) { app.pulse_tab = i as u8; }
        x += widths[i];
    }
    if one_row {
        let dx = x + divider_w * 0.5;
        p.line_segment([Pos2::new(dx, tabs_rect.top() + 10.0), Pos2::new(dx, tabs_rect.bottom() - 10.0)], Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 70)));
    }
    let filters_rect = if one_row {
        Rect::from_min_size(Pos2::new(bar.left(), bar.top()), Vec2::new(bar_w, 36.0))
    } else {
        Rect::from_min_size(Pos2::new(bar.left(), bar.top() + 44.0), Vec2::new(filters_w + 12.0, 36.0))
    };
    if !one_row { p.rect(filters_rect, 18.0, capsule_fill, capsule_stroke, StrokeKind::Inside); }
    let mut fx = filters_rect.left() + 6.0 + if one_row { tabs_w + divider_w } else { 0.0 };
    for f in 0..4usize {
        let seg = Rect::from_min_size(Pos2::new(fx, filters_rect.top() + 4.0), Vec2::new(widths[2 + f], 28.0));
        let active = app.pulse_tab == 0 && app.pulse_filter == f as u8;
        if active { p.rect_filled(seg, 14.0, filter_active); }
        p.text(seg.center(), Align2::CENTER_CENTER, labels[2 + f], font.clone(), if active { Color32::WHITE } else { Color32::from_white_alpha(225) });
        if click && ptr.map(|q| seg.contains(q)).unwrap_or(false) { app.pulse_filter = f as u8; app.pulse_tab = 0; }
        fx += widths[2 + f];
    }
}

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();
    let accent = col(p.accent);
    let avail = ui.available_width();

    // Sync persistent votes into the in-memory quick lookup.
    for id in app.state.pulse_voted_ids.clone() { app.pulse_voted.insert(id); }

    // ---------- Purple Pulse hero (full-bleed dentro de la vista, como Wand) ----------
    let hero_h = if avail >= 760.0 { 204.0 } else { 250.0 };
    let (hr, _) = ui.allocate_exact_size(Vec2::new(avail, hero_h), Sense::hover());
    let view_clip = ui.clip_rect();
    let outer_pad = ((view_clip.width() - avail) * 0.5).max(0.0);
    let top_pad = (hr.top() - view_clip.top()).max(0.0);
    let full_bleed = outer_pad > 0.5;
    let bleed = Rect::from_min_max(Pos2::new(hr.left() - outer_pad, hr.top() - top_pad), Pos2::new(hr.right() + outer_pad, hr.bottom()));
    let hero_paint = if full_bleed { bleed } else { hr };
    let hero_w_paint = hero_paint.width();
    let hero_h_paint = hero_paint.height();
    let hero_clip = hero_paint.intersect(view_clip);
    let painter = ui.painter_at(hero_clip);
    let hero_rad = if full_bleed { 0.0_f32 } else { 16.0_f32 };
    rounded_hgrad(&painter, hero_paint, [hero_rad; 4], [24, 16, 38, 255], [154, 46, 200, 255]);
    if !full_bleed {
        // Soft top vignette aligned with topbar (#16191d) y fade inferior solo cuando va encapsulado.
        let top_fade = Rect::from_min_max(hero_paint.left_top(), Pos2::new(hero_paint.right(), hero_paint.top() + 34.0));
        rounded_vgrad(&painter, top_fade, [hero_rad, hero_rad, 0.0, 0.0], [22, 25, 29, 130], [22, 25, 29, 0]);
        let bot_fade = Rect::from_min_max(Pos2::new(hero_paint.left(), hero_paint.bottom() - 52.0), hero_paint.right_bottom());
        rounded_vgrad(&painter, bot_fade, [0.0, 0.0, hero_rad, hero_rad], [p.canvas[0], p.canvas[1], p.canvas[2], 0], [p.canvas[0], p.canvas[1], p.canvas[2], 145]);
    } else {
        // Full-bleed: integrado con el topbar, sin cápsula ni borde; leve degradado al canvas.
        let top_fade = Rect::from_min_max(hero_paint.left_top(), Pos2::new(hero_paint.right(), hero_paint.top() + 30.0));
        rounded_vgrad(&painter, top_fade, [0.0; 4], [22, 25, 29, 120], [22, 25, 29, 0]);
        let bot_fade = Rect::from_min_max(Pos2::new(hero_paint.left(), hero_paint.bottom() - 26.0), hero_paint.right_bottom());
        rounded_vgrad(&painter, bot_fade, [0.0; 4], [p.canvas[0], p.canvas[1], p.canvas[2], 0], [p.canvas[0], p.canvas[1], p.canvas[2], 70]);
    }
    // decorative stars and planet arcs
    let seed = 31u32;
    let mut rnd = seed;
    for _ in 0..62 {
        rnd = rnd.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = hero_paint.left() + (rnd % 1000) as f32 / 1000.0 * hero_w_paint;
        rnd = rnd.wrapping_mul(1664525).wrapping_add(1013904223);
        let y = hero_paint.top() + (rnd % 1000) as f32 / 1000.0 * hero_h_paint;
        // Keep the tab/filter pills band clear of bright stars so none shine behind pill labels.
        let in_pills_zone = x < hr.left() + avail * 0.78 && y > hr.top() + 88.0 && y < hr.top() + 162.0;
        if !in_pills_zone {
            painter.circle_filled(Pos2::new(x, y), 0.8 + (rnd % 2) as f32 * 0.6, Color32::from_white_alpha(34 + (rnd % 48) as u8));
        }
    }
    painter.circle_stroke(hero_paint.right_top() + Vec2::new(-92.0, 36.0), 120.0, Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(230, 190, 255, 45)));
    painter.circle_filled(hero_paint.right_top() + Vec2::new(-86.0, 38.0), 82.0, Color32::from_rgba_unmultiplied(170, 110, 255, 26));
    if avail >= 620.0 {
        if let Some(tid) = app.art.wand_rocket.as_ref().map(|t| t.id()) {
            let rr = Rect::from_min_size(hero_paint.right_top() + Vec2::new(-238.0, -8.0), Vec2::new(214.0, 214.0));
            painter.image(tid, rr, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        } else {
            draw_rocket(ui, hero_paint.right_top() + Vec2::new(-100.0, 66.0), 0.96);
        }
    }
    if !full_bleed {
        painter.rect_stroke(hero_paint, hero_rad, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 26)), StrokeKind::Inside);
    }

    let inner_w = avail - 36.0;
    let mut hero_ui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(hr.min + Vec2::new(20.0, 16.0), Vec2::new(inner_w, hero_h - 30.0))).layout(Layout::top_down(egui::Align::Min)));
    hero_ui.set_width(if avail >= 760.0 { (inner_w - 180.0).min(700.0) } else { inner_w });
    {
        let ui = &mut hero_ui;
        ui.label(RichText::new("Pulse").font(fid(31.0, FONT_BOLD)).color(Color32::WHITE));
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(tr(lang, "Usa tus Boosts para ayudar a la comunidad a decidir qué juegos admitiremos próximamente o canjéalos por más tiempo de juego.", "Spend Boosts to help the community decide which games we support next or redeem them for more play time.")).font(fid(12.3, FONT_SEMI)).color(Color32::from_rgb(238, 232, 250))).wrap());
        ui.add_space(12.0);
        let bar_w = if avail >= 760.0 { (inner_w - 180.0).min(700.0) } else { inner_w };
        pulse_segmented_bar(ui, app, lang, bar_w);
    }

    ui.add_space(16.0);
    if app.pulse_tab == 1 {
        egui::Frame::new().fill(col(p.surface)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(16)).inner_margin(egui::Margin::same(22)).show(ui, |ui| {
            ui.horizontal(|ui| {
                let (ic, _) = ui.allocate_exact_size(Vec2::new(24.0, 24.0), Sense::hover());
                paint_bulb(ui.painter(), Pos2::new(ic.left() + 10.0, ic.center().y), accent);
                ui.label(RichText::new(tr(lang, "Ideas de la comunidad", "Community ideas")).font(fid(18.0, FONT_BOLD)).color(col(p.text_primary)));
            });
            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new(tr(lang, "El tablero público de ideas necesita un backend. En esta demo local puedes proponer mejoras en el repositorio de Crox y respaldar los juegos de la cola con tus Boosts.", "The public ideas board needs a backend. In this local demo you can suggest improvements in the Crox repository and back queue games with your Boosts.")).font(fid(12.5, FONT_UI)).color(col(p.text_muted))).wrap());
            ui.add_space(10.0);
            if ui.add(egui::Button::new(RichText::new(tr(lang, "← Volver a Juegos y votar", "← Back to Games and vote")).font(fid(12.0, FONT_BOLD)).color(col(p.accent_text))).fill(accent).corner_radius(CornerRadius::same(12)).min_size(Vec2::new(0.0, 34.0))).clicked() { app.pulse_tab = 0; app.pulse_filter = 0; }
        });
        ui.add_space(14.0);
    }

    // ---------- Filters for queue ----------
    let mut indices: Vec<usize> = (0..app.state.queue.len()).collect();
    match app.pulse_filter {
        1 => indices.retain(|&i| app.state.queue[i].kind_en.eq_ignore_ascii_case("upcoming")),
        2 => indices.retain(|&i| app.pulse_voted.contains(&app.state.queue[i].id)),
        _ => {}
    }
    if app.pulse_filter == 0 || app.pulse_filter == 1 || app.pulse_filter == 2 { indices.sort_by(|&a, &b| app.state.queue[b].boosts.cmp(&app.state.queue[a].boosts)); }
    else { indices.sort_by(|&a, &b| app.state.queue[a].position.cmp(&app.state.queue[b].position)); }

    let wide = avail >= 860.0;
    let rail_w = if wide { (avail * 0.27).clamp(250.0, 300.0) } else { avail };
    let main_w = if wide { avail - rail_w - 18.0 } else { avail };
    let mut boosted: Option<usize> = None;
    let mut claim_daily = false;
    let mut copy_invite = false;
    let mut demo_refill = false;

    let draw_main = |ui: &mut egui::Ui, app: &CroxApp, boosted: &mut Option<usize>| {
        if app.pulse_tab == 1 {
            // Ideas subtab shows only side rail alongside; keep the right column filled below.
            return;
        }
        if indices.is_empty() {
            card(ui, &p, |ui| { ui.label(RichText::new(tr(lang, "No hay juegos que coincidan con este filtro. Prueba «Más votados» o vota un juego para verlo en «Tus votos».", "No games match this filter. Try Most voted or vote for a game to see it in Your votes.")).font(fid(12.0, FONT_UI)).color(col(p.text_muted))); });
            return;
        }
        // first place
        let i0 = indices[0];
        let first_w = ui.available_width();
        if draw_featured(ui, app, &p, lang, i0, 1, first_w, 166.0) { *boosted = Some(i0); }
        ui.add_space(12.0);
        // second + third
        if indices.len() > 1 {
            let gap = 12.0;
            let cols = if first_w >= 560.0 { 2 } else { 1 };
            let cw = (first_w - gap * (cols - 1) as f32) / cols as f32;
            let podium_last = indices.len().min(3);
            for chunk in indices[1..podium_last].chunks(cols) {
                ui.horizontal_top(|ui| {
                    for (j, &idx) in chunk.iter().enumerate() {
                        if j > 0 { ui.add_space(gap); }
                        ui.allocate_ui_with_layout(Vec2::new(cw, 0.0), Layout::top_down(egui::Align::Min), |ui| {
                            ui.set_width(cw);
                            if draw_featured(ui, app, &p, lang, idx, indices.iter().position(|&x| x == idx).unwrap_or(0) + 1, cw, 132.0) { *boosted = Some(idx); }
                        });
                    }
                });
                ui.add_space(12.0);
            }
        }
        // remaining rows
        if indices.len() > 3 {
            ui.add_space(2.0);
            for (rank0, &idx) in indices[3..].iter().enumerate() {
                if draw_queue_row(ui, app, &p, lang, idx, rank0 + 4) { *boosted = Some(idx); }
                ui.add_space(8.0);
            }
        }
    };

    if wide {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(main_w);
                draw_main(ui, app, &mut boosted);
            });
            ui.add_space(18.0);
            ui.vertical(|ui| {
                ui.set_width(rail_w);
                draw_rail(ui, app, &p, lang, rail_w, &mut claim_daily, &mut copy_invite, &mut demo_refill);
            });
        });
    } else {
        draw_main(ui, app, &mut boosted);
        ui.add_space(8.0);
        draw_rail(ui, app, &p, lang, avail, &mut claim_daily, &mut copy_invite, &mut demo_refill);
    }

    if let Some(i) = boosted {
        if app.state.boost_balance > 0 {
            if app.pulse_voted.contains(&app.state.queue[i].id) {
                app.notify(tr(lang, "Ya has votado por este juego en esta sesión.", "You already boosted this game in this session."), false);
            } else {
                app.state.boost_balance -= 1;
                app.state.queue[i].boosts += 1;
                let id = app.state.queue[i].id.clone();
                app.pulse_voted.insert(id.clone());
                if !app.state.pulse_voted_ids.contains(&id) { app.state.pulse_voted_ids.push(id); }
                app.state.pulse_votes = app.state.pulse_votes.saturating_add(1);
                let title = app.state.queue[i].title.clone();
                app.mark_dirty();
                app.notify(format!("⚡ Boost aplicado a {title} ({} restantes)", app.state.boost_balance), false);
            }
        } else {
            app.notify(tr(lang, "No te quedan Boosts. Reclama la recompensa diaria o usa la recarga de demostración.", "You have no Boosts left. Claim the daily reward or use the demo refill."), true);
        }
    }
    if claim_daily {
        let today = today_key();
        let last = app.state.pulse_last_daily.strip_prefix("day-").and_then(|s| s.parse::<i64>().ok());
        if last != Some(today) {
            app.state.pulse_streak = if last == Some(today - 1) { app.state.pulse_streak.saturating_add(1) } else { 1 };
            app.state.pulse_last_daily = format!("day-{today}");
            app.state.boost_balance = app.state.boost_balance.saturating_add(8);
            app.state.pulse_votes = app.state.pulse_votes.saturating_add(8);
            app.mark_dirty();
            app.notify(tr(lang, "Recompensa diaria abierta: +8 Boosts (local, sin servidor).", "Daily reward opened: +8 Boosts (local, no server)."), false);
        }
    }
    if copy_invite {
        ui.ctx().copy_text("https://dreftian.github.io/Crox/".to_string());
        app.notify(tr(lang, "Enlace de invitación copiado. La recompensa de +100 Boosts es una referencia de Wand y no se acredita en esta demo local.", "Invite link copied. The +100 Boosts reward is a Wand reference and is not credited in this local demo."), false);
    }
    if demo_refill {
        app.state.boost_balance = app.state.boost_balance.saturating_add(3);
        app.mark_dirty();
        app.notify(tr(lang, "Recarga de demostración: +3 Boosts locales.", "Demo refill: +3 local Boosts."), false);
    }
}

fn draw_rail(ui: &mut egui::Ui, app: &mut CroxApp, p: &ThemePalette, lang: Language, rail_w: f32, claim_daily: &mut bool, copy_invite: &mut bool, demo_refill: &mut bool) {
    let purple_border = Color32::from_rgba_unmultiplied(176, 132, 255, 70);
    let panel_fill = Color32::from_rgb(30, 22, 48);
    let muted_lilac = Color32::from_rgb(202, 170, 240);
    // Mission title above card
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(lang, "Gana boosts", "Earn boosts")).font(fid(17.0, FONT_BOLD)).color(Color32::WHITE));
    });
    ui.add_space(2.0);
    ui.add(egui::Label::new(RichText::new(tr(lang, "¡Completa estas misiones para obtener más Boosts!", "Complete these missions to earn more Boosts!")).font(fid(11.3, FONT_SEMI)).color(Color32::from_rgb(206, 188, 238))).wrap());
    ui.add_space(8.0);
    side_panel(ui, panel_fill, purple_border, rail_w, |ui| {
        let total_w = ui.available_width();
        let (row_r, _) = ui.allocate_exact_size(Vec2::new(total_w, 60.0), Sense::hover());
        let mid_x = row_r.left() + total_w * 0.42;
        ui.painter().line_segment(
            [Pos2::new(mid_x, row_r.top() + 4.0), Pos2::new(mid_x, row_r.bottom() - 4.0)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(176, 132, 255, 44)),
        );
        let left_r = Rect::from_min_max(row_r.left_top(), Pos2::new(mid_x - 8.0, row_r.bottom()));
        let right_r = Rect::from_min_max(Pos2::new(mid_x + 14.0, row_r.top()), row_r.right_bottom());
        let mut left_ui = ui.new_child(egui::UiBuilder::new().max_rect(left_r).layout(Layout::top_down(egui::Align::Min)));
        left_ui.label(RichText::new(format_count(app.state.boost_balance)).font(fid(27.0, FONT_BOLD)).color(Color32::from_rgb(234, 190, 255)));
        left_ui.label(RichText::new("Boosts").font(fid(11.5, FONT_SEMI)).color(Color32::from_rgb(198, 176, 228)));
        let mut right_ui = ui.new_child(egui::UiBuilder::new().max_rect(right_r).layout(Layout::top_down(egui::Align::Min)));
        right_ui.label(RichText::new(format!("+{}", app.state.pulse_votes)).font(fid(27.0, FONT_BOLD)).color(Color32::WHITE));
        right_ui.add(egui::Label::new(RichText::new(tr(lang, "Ganados esta semana", "Earned this week")).font(fid(10.5, FONT_SEMI)).color(Color32::from_rgb(198, 176, 228))).wrap());
    });
    ui.add_space(12.0);
    let today = today_key();
    let last = app.state.pulse_last_daily.strip_prefix("day-").and_then(|s| s.parse::<i64>().ok());
    let claimed = last == Some(today);
    side_panel(ui, Color32::from_rgb(36, 22, 52), purple_border, rail_w, |ui| {
        ui.label(RichText::new(tr(lang, "RECOMPENSA DIARIA", "DAILY REWARD")).font(fid(9.5, FONT_BOLD)).color(muted_lilac));
        ui.add_space(2.0);
        // Wand muestra "Listo" cuando la recompensa está disponible.
        ui.label(RichText::new(if claimed { tr(lang, "Reclamada", "Claimed") } else { tr(lang, "Listo", "Ready") }).font(fid(17.0, FONT_BOLD)).color(Color32::WHITE));
        ui.add_space(8.0);
        let full_w = ui.available_width();
        let (row, _) = ui.allocate_exact_size(Vec2::new(full_w, 34.0), Sense::hover());
        let painter = ui.painter().clone();
        let btn_w = 132.0_f32.min(full_w * 0.58);
        let btn = Rect::from_min_size(row.left_top(), Vec2::new(btn_w, 34.0));
        let btn_fill = if claimed { Color32::from_rgb(62, 46, 82) } else { Color32::from_rgb(244, 176, 255) };
        let btn_text = if claimed { Color32::from_rgb(190, 180, 210) } else { Color32::from_rgb(40, 16, 62) };
        painter.rect_filled(btn, 16.0, btn_fill);
        let label = if claimed { tr(lang, "Vuelve mañana", "Come back tomorrow").to_string() } else { tr(lang, "Abrir", "Open").to_string() };
        let tw = painter.layout_no_wrap(label.clone(), fid(11.6, FONT_BOLD), btn_text).size().x;
        let content_w = 12.0 + 5.0 + tw;
        let sx = btn.center().x - content_w * 0.5;
        if !claimed {
            // Cofre/regalo vectorial
            let bc = Pos2::new(sx + 6.0, btn.center().y);
            painter.rect_filled(Rect::from_min_size(Pos2::new(bc.x - 6.0, bc.y - 2.5), Vec2::new(12.0, 7.0)), 1.5, btn_text);
            painter.rect_filled(Rect::from_min_size(Pos2::new(bc.x - 6.5, bc.y - 5.0), Vec2::new(13.0, 3.0)), 1.0, btn_text);
            painter.line_segment([Pos2::new(bc.x, bc.y - 5.0), Pos2::new(bc.x, bc.y + 4.5)], Stroke::new(1.0_f32, btn_fill));
        }
        painter.text(Pos2::new(sx + 12.0 + 5.0, btn.center().y), Align2::LEFT_CENTER, &label, fid(11.6, FONT_BOLD), btn_text);
        let resp = ui.allocate_rect(btn, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.clicked() && !claimed { *claim_daily = true; }
        // Temporizador de reinicio (medianoche UTC) en píldora con reloj vectorial.
        let timer = Rect::from_min_size(Pos2::new(btn.right() + 8.0, row.top()), Vec2::new((row.right() - btn.right() - 8.0).max(0.0), 34.0));
        if timer.width() > 60.0 {
            painter.rect_filled(timer, 17.0, Color32::from_rgb(54, 40, 74));
            let secs = chrono::Utc::now().timestamp().rem_euclid(86_400);
            let rem = (86_400 - secs).max(0);
            let clock = format!("{:02}:{:02}:{:02}", rem / 3600, (rem % 3600) / 60, rem % 60);
            let cw = painter.layout_no_wrap(clock.clone(), fid(10.6, FONT_BOLD), Color32::WHITE).size().x;
            let content = 12.0 + 5.0 + cw;
            let tx = timer.center().x - content * 0.5;
            let cc = Pos2::new(tx + 6.0, timer.center().y);
            painter.circle_stroke(cc, 5.6, Stroke::new(1.4_f32, Color32::WHITE));
            painter.line_segment([cc, cc + Vec2::new(0.0, -3.4)], Stroke::new(1.3_f32, Color32::WHITE));
            painter.line_segment([cc, cc + Vec2::new(2.6, 1.2)], Stroke::new(1.3_f32, Color32::WHITE));
            painter.text(Pos2::new(tx + 17.0, timer.center().y), Align2::LEFT_CENTER, clock, fid(10.6, FONT_BOLD), Color32::WHITE);
        }
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new(tr(lang, "Recompensa local de demostración; no hay servidor ni premios reales.", "Local demo reward; no server or real prizes.")).font(fid(9.8, FONT_UI)).color(Color32::from_rgb(176, 160, 204))).wrap());
    });
    ui.add_space(12.0);
    side_panel(ui, panel_fill, purple_border, rail_w, |ui| {
        // Cabecera con iconos vectoriales: calendario para la racha y llama para el contador.
        let full_w = ui.available_width();
        let (head, _) = ui.allocate_exact_size(Vec2::new(full_w, 16.0), Sense::hover());
        let painter = ui.painter().clone();
        paint_calendar(&painter, Pos2::new(head.left() + 5.5, head.center().y + 0.5), Color32::from_rgb(214, 140, 255));
        painter.text(Pos2::new(head.left() + 18.0, head.center().y), Align2::LEFT_CENTER, tr(lang, "RECOMPENSA DE RACHA DIARIA", "DAILY STREAK REWARD"), fid(9.5, FONT_BOLD), muted_lilac);
        let count = format!("{}", app.state.pulse_streak);
        painter.text(Pos2::new(head.right() - 2.0, head.center().y), Align2::RIGHT_CENTER, &count, fid(10.8, FONT_BOLD), Color32::from_rgb(234, 176, 255));
        let cw = painter.layout_no_wrap(count.clone(), fid(10.8, FONT_BOLD), Color32::WHITE).size().x;
        paint_flame(&painter, Pos2::new(head.right() - 10.0 - cw, head.center().y + 0.3), 0.62, Color32::from_rgb(214, 140, 255));
        ui.add_space(8.0);
        let streak = app.state.pulse_streak.clamp(0, 5);
        let (bar_r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
        let painter = ui.painter().clone();
        let col_w = bar_r.width() / 5.0;
        for d in 0..5 {
            let active = d < streak as usize % 5 && streak > 0 || (streak == 5 && d < 5);
            let label = format!("Día {}", d + 1);
            let cx = bar_r.left() + col_w * (d as f32 + 0.5);
            if d > 0 { painter.line_segment([Pos2::new(bar_r.left() + col_w * d as f32, bar_r.top() + 10.0), Pos2::new(bar_r.left() + col_w * d as f32, bar_r.top() + 14.0)], Stroke::new(1.0_f32, Color32::from_rgb(100, 80, 130))); }
            let w = col_w - 10.0;
            let seg = Rect::from_min_size(Pos2::new(cx - w * 0.5, bar_r.top() + 7.0), Vec2::new(w, 5.0));
            painter.rect_filled(seg, 3.0, if active { Color32::from_rgb(228, 150, 255) } else { Color32::from_rgb(70, 54, 96) });
            let c = if active { Color32::from_rgb(245, 225, 255) } else { Color32::from_rgb(166, 148, 194) };
            painter.text(Pos2::new(cx, bar_r.top() + 26.0), Align2::CENTER_CENTER, label, FontId::proportional(9.3), c);
        }
        ui.add_space(6.0);
        ui.label(RichText::new(if claimed { tr(lang, "✓ Hoy ya cuenta", "✓ Today counts") } else { tr(lang, "Reclama la recompensa diaria para sumar hoy", "Claim the daily reward to count today") }).font(fid(10.6, FONT_SEMI)).color(Color32::from_rgb(218, 178, 240)));
        ui.add(egui::Label::new(RichText::new(tr(lang, "Racha local: se guarda en tu equipo y avanza con días consecutivos (UTC).", "Local streak: stored on your device and advances on consecutive days (UTC).")).font(fid(9.8, FONT_UI)).color(Color32::from_rgb(176, 160, 204))).wrap());
    });
    ui.add_space(12.0);
    side_panel(ui, panel_fill, purple_border, rail_w, |ui| {
        ui.label(RichText::new(tr(lang, "HAZ RECOMENDACIONES A TUS AMIGOS", "RECOMMEND TO YOUR FRIENDS")).font(fid(9.5, FONT_BOLD)).color(muted_lilac));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(RichText::new(tr(lang, "Invita a amigos a Crox y comparte el proyecto. En Wand la misión muestra +100 Boosts como referencia; aquí solo se copia el enlace.", "Invite friends to Crox and share the project. Wand shows +100 Boosts for reference; here only the link is copied.")).font(fid(10.6, FONT_UI)).color(Color32::from_rgb(212, 196, 236))).wrap());
        });
        ui.add_space(6.0);
        if ui.add(egui::Button::new(RichText::new(format!("Copiar invitación  ·  +100", )).font(fid(10.8, FONT_BOLD)).color(Color32::from_rgb(234, 190, 255))).fill(Color32::from_rgb(56, 36, 82)).stroke(Stroke::new(1.0_f32, purple_border)).corner_radius(CornerRadius::same(12)).min_size(Vec2::new(0.0, 29.0))).clicked() { *copy_invite = true; }
    });
    ui.add_space(12.0);
    // ---------- Misiones del rail (paridad Wand Pulse) ----------
    side_panel(ui, Color32::from_rgb(34, 24, 52), purple_border, rail_w, |ui| {
        let full_w = ui.available_width();
        let (head, _) = ui.allocate_exact_size(Vec2::new(full_w, 20.0), Sense::hover());
        let painter = ui.painter().clone();
        painter.text(Pos2::new(head.left() + 2.0, head.center().y), Align2::LEFT_CENTER, tr(lang, "MISIONES", "MISSIONS"), fid(9.5, FONT_BOLD), muted_lilac);
        // Contadores a la derecha: Misiones 3/7 (activo) y Redes 0/5.
        let chip_font = fid(9.4, FONT_BOLD);
        let redes = tr(lang, "Redes 0/5", "Social 0/5");
        let misiones = tr(lang, "Misiones 3/7", "Missions 3/7");
        let w2 = painter.layout_no_wrap(redes.to_string(), chip_font.clone(), Color32::WHITE).size().x + 16.0;
        let w1 = painter.layout_no_wrap(misiones.to_string(), chip_font.clone(), Color32::WHITE).size().x + 16.0;
        let c2 = Rect::from_min_size(Pos2::new(head.right() - w2, head.top() + 1.0), Vec2::new(w2, 18.0));
        painter.rect_filled(c2, 9.0, Color32::from_rgba_unmultiplied(255, 255, 255, 16));
        painter.text(c2.center(), Align2::CENTER_CENTER, redes, chip_font.clone(), Color32::from_rgb(190, 178, 214));
        let c1 = Rect::from_min_size(Pos2::new(c2.left() - w1 - 5.0, head.top() + 1.0), Vec2::new(w1, 18.0));
        painter.rect_filled(c1, 9.0, Color32::from_rgb(86, 52, 136));
        painter.text(c1.center(), Align2::CENTER_CENTER, misiones, chip_font.clone(), Color32::WHITE);
        ui.add_space(4.0);
        let missions: [(&str, &str, u32, u32); 4] = [
            (tr(lang, "Te damos la bienvenida de nuevo", "Welcome back"), tr(lang, "Inicia sesión en Crox", "Sign in to Crox"), 1, 1),
            (tr(lang, "Ver anuncios", "Watch ads"), tr(lang, "Recompensa de referencia de Wand", "Wand reference reward"), 0, 3),
            (tr(lang, "Prueba un juego nuevo", "Try a new game"), tr(lang, "Elige un juego de la cola", "Pick a game from the queue"), 0, 1),
            (tr(lang, "Juega a tope", "Play a lot"), tr(lang, "Acumula horas de juego", "Accumulate play time"), 2, 2),
        ];
        for (title, _hint, done, target) in missions {
            let (row, _) = ui.allocate_exact_size(Vec2::new(full_w, 26.0), Sense::hover());
            let painter = ui.painter().clone();
            let complete = done >= target;
            let bullet = Pos2::new(row.left() + 7.0, row.center().y);
            if complete {
                painter.circle_filled(bullet, 6.0, Color32::from_rgb(214, 140, 255));
                painter.line_segment([bullet + Vec2::new(-2.8, 0.1), bullet + Vec2::new(-0.6, 2.3)], Stroke::new(1.3_f32, Color32::from_rgb(34, 24, 52)));
                painter.line_segment([bullet + Vec2::new(-0.6, 2.3), bullet + Vec2::new(3.0, -2.2)], Stroke::new(1.3_f32, Color32::from_rgb(34, 24, 52)));
            } else {
                painter.circle_stroke(bullet, 5.2, Stroke::new(1.3_f32, Color32::from_rgb(150, 128, 186)));
            }
            let tc = if complete { Color32::from_rgb(224, 206, 248) } else { Color32::from_rgb(236, 228, 248) };
            let max_tw = (row.width() - 58.0).max(60.0);
            let galley = painter.layout(title.to_string(), fid(10.8, FONT_SEMI), tc, max_tw);
            let th = galley.size().y;
            painter.galley(Pos2::new(row.left() + 19.0, row.center().y - th * 0.5), galley, tc);
            let prog = format!("{done}/{target}");
            let pc = if complete { Color32::from_rgb(214, 140, 255) } else { Color32::from_rgb(176, 162, 204) };
            painter.text(Pos2::new(row.right() - 2.0, row.center().y), Align2::RIGHT_CENTER, prog, fid(10.4, FONT_BOLD), pc);
        }
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(tr(lang, "Misiones de referencia local: los anuncios y recompensas en red no están disponibles sin backend.", "Reference missions: ads and network rewards are not available without a backend.")).font(fid(9.4, FONT_UI)).color(Color32::from_rgb(176, 160, 204))).wrap());
    });
    ui.add_space(12.0);
    side_panel(ui, col(p.surface), col(p.border), rail_w, |ui| {
        ui.label(RichText::new(tr(lang, "¿Cómo funcionan los Boosts?", "How do Boosts work?")).font(fid(12.0, FONT_BOLD)).color(col(p.text_primary)));
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(tr(lang, "Cada Boost de tu saldo suma un voto al juego elegido y queda guardado en tu perfil local. La cola y las recompensas son una demostración local del diseño de Wand, sin backend.", "Each Boost from your balance adds a vote to the selected game and is saved in your local profile. Queue and rewards are a local demonstration of Wand's design, with no backend.")).font(fid(10.6, FONT_UI)).color(col(p.text_muted))).wrap());
        ui.add_space(6.0);
        if ui.add(egui::Button::new(RichText::new(tr(lang, "Recarga de prueba: +3 Boosts", "Test refill: +3 Boosts")).font(fid(10.6, FONT_SEMI)).color(col(p.text_primary))).fill(col(p.surface_alt)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 28.0))).clicked() { *demo_refill = true; }
    });
}
