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
        let g = [Color32::from_rgb(46, 28, 82), Color32::from_rgb(85, 54, 148)];
        let steps = 16;
        for s in 0..steps {
            let c = Color32::from_rgb((g[0].r() as f32 + (g[1].r() - g[0].r()) as f32 * s as f32 / steps as f32) as u8, (g[0].g() as f32 + (g[1].g() - g[0].g()) as f32 * s as f32 / steps as f32) as u8, (g[0].b() as f32 + (g[1].b() - g[0].b()) as f32 * s as f32 / steps as f32) as u8);
            painter.rect_filled(Rect::from_min_max(Pos2::new(r.left() + w * s as f32 / steps as f32, r.top()), Pos2::new(r.left() + w * (s + 1) as f32 / steps as f32 + 1.0, r.bottom())), 0.0, c);
        }
    }
    // readability overlays
    let veil = if rank == 1 { 14 } else { 8 };
    painter.rect_filled(r, rad, Color32::from_rgba_unmultiplied(12, 8, 26, veil));
    painter.rect_filled(Rect::from_min_max(Pos2::new(r.left(), r.bottom() - h * 0.62), r.max), rad, Color32::from_rgba_unmultiplied(10, 7, 22, if rank == 1 { 188 } else { 172 }));
    painter.rect_stroke(r, rad, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 38)), StrokeKind::Inside);
    let rank_size = if rank == 1 { 38.0 } else { 28.0 };
    let rank_pos = r.left_top() + Vec2::new(16.0, if rank == 1 { 8.0 } else { 10.0 });
    painter.text(rank_pos, Align2::LEFT_TOP, format!("{rank}"), FontId::proportional(rank_size), Color32::from_white_alpha(235));
    // boosts chip right-top
    let count_label = format!("⚡ {} Boost", format_count(item.boosts));
    let pill_w = (count_label.chars().count() as f32 * 6.2 + 22.0).min(w - 100.0);
    let pill = Rect::from_min_size(r.right_top() + Vec2::new(-pill_w - 12.0, 12.0), Vec2::new(pill_w, 24.0));
    painter.rect_filled(pill, 12.0, Color32::from_rgba_unmultiplied(16, 12, 30, 185));
    painter.text(pill.center(), Align2::CENTER_CENTER, ellipsize(&count_label, ((pill_w - 14.0) / 6.2) as usize), FontId::proportional(10.5), Color32::from_rgb(250, 226, 130));
    // title & meta bottom-left
    let title_size = if rank == 1 { 22.0 } else { 15.5 };
    let title = if rank == 1 { item.title.clone() } else { ellipsize(&item.title, ((w - 30.0) / (title_size * 0.56)) as usize) };
    let title_pos = Pos2::new(r.left() + 16.0, r.bottom() - if rank == 1 { 74.0 } else { 66.0 });
    painter.text(title_pos, Align2::LEFT_BOTTOM, title, FontId::proportional(title_size), Color32::WHITE);
    let kind = tr(lang, &item.kind_es, &item.kind_en);
    let meta = format!("{}  ·  {}  ·  {}", item.platform, kind, item.creator);
    painter.text(Pos2::new(r.left() + 16.0, r.bottom() - if rank == 1 { 48.0 } else { 44.0 }), Align2::LEFT_BOTTOM, ellipsize(&meta, ((w - 130.0) / 6.0) as usize), FontId::proportional(11.0), Color32::from_white_alpha(205));
    let btn_w = if rank == 1 { 106.0 } else { 86.0 };
    let btn_r = Rect::from_min_size(Pos2::new(r.left() + 16.0, r.bottom() - if rank == 1 { 40.0 } else { 36.0 }), Vec2::new(btn_w, if rank == 1 { 30.0 } else { 26.0 }));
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

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();
    let accent = col(p.accent);
    let avail = ui.available_width();

    // Sync persistent votes into the in-memory quick lookup.
    for id in app.state.pulse_voted_ids.clone() { app.pulse_voted.insert(id); }

    // ---------- Purple Pulse hero ----------
    let hero_h = if avail >= 760.0 { 204.0 } else { 250.0 };
    let (hr, _) = ui.allocate_exact_size(Vec2::new(avail, hero_h), Sense::hover());
    let painter = ui.painter().clone();
    // Wand 12.82.0: banner morado a sangre con desvanecimiento inferior hacia el canvas oscuro (#14161b).
    let bleed = hr.expand2(Vec2::new(24.0, 0.0));
    let steps = 28;
    for s in 0..steps {
        let t = s as f32 / (steps - 1) as f32;
        let c = Color32::from_rgb((34.0 + 122.0 * t.powi(2)) as u8, (13.0 + 22.0 * t) as u8, (48.0 + 147.0 * t.powi(2)) as u8);
        painter.rect_filled(Rect::from_min_max(Pos2::new(bleed.left() + bleed.width() * s as f32 / steps as f32, bleed.top()), Pos2::new(bleed.left() + bleed.width() * (s + 1) as f32 / steps as f32 + 1.0, bleed.bottom())), 0.0, c);
    }
    for k in 0..10 {
        let a = ((k as f32 / 9.0) * 190.0) as u8;
        let y0 = bleed.bottom() - 46.0 + k as f32 * 4.6;
        painter.rect_filled(Rect::from_min_max(Pos2::new(bleed.left(), y0), Pos2::new(bleed.right(), y0 + 5.2)), 0.0, Color32::from_rgba_unmultiplied(20, 22, 27, a));
    }
    // decorative stars and planet arcs
    let seed = 31u32;
    let mut rnd = seed;
    for _ in 0..52 {
        rnd = rnd.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = hr.left() + (rnd % 1000) as f32 / 1000.0 * avail;
        rnd = rnd.wrapping_mul(1664525).wrapping_add(1013904223);
        let y = hr.top() + (rnd % 1000) as f32 / 1000.0 * hero_h;
        painter.circle_filled(Pos2::new(x, y), 1.0 + (rnd % 2) as f32, Color32::from_white_alpha(55 + (rnd % 70) as u8));
    }
    painter.circle_stroke(hr.right_top() + Vec2::new(-86.0, 28.0), 108.0, Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(230, 190, 255, 45)));
    painter.circle_filled(hr.right_top() + Vec2::new(-80.0, 30.0), 74.0, Color32::from_rgba_unmultiplied(170, 110, 255, 26));
    if avail >= 620.0 {
        if let Some(tid) = app.art.wand_rocket.as_ref().map(|t| t.id()) {
            let rr = Rect::from_min_size(hr.right_top() + Vec2::new(-234.0, -8.0), Vec2::new(224.0, 224.0));
            painter.image(tid, rr, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        } else {
            draw_rocket(ui, hr.right_top() + Vec2::new(-96.0, 62.0), 0.96);
        }
    }
    // borde inferior sutil a sangre (sin caja redondeada cerrada como en Wand)
    painter.line_segment([Pos2::new(bleed.left(), bleed.bottom()), Pos2::new(bleed.right(), bleed.bottom())], Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 22)));

    let inner_w = avail - 36.0;
    let mut hero_ui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(hr.min + Vec2::new(20.0, 16.0), Vec2::new(inner_w, hero_h - 30.0))).layout(Layout::top_down(egui::Align::Min)));
    hero_ui.set_width(if avail >= 760.0 { (inner_w - 180.0).min(700.0) } else { inner_w });
    {
        let ui = &mut hero_ui;
        ui.label(RichText::new("Pulse").font(fid(31.0, FONT_BOLD)).color(Color32::WHITE));
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(tr(lang, "Usa tus Boosts para ayudar a la comunidad a decidir qué juegos admitiremos próximamente o cánjealos por más tiempo de juego.", "Spend Boosts to help the community decide which games we support next or redeem them for more play time.")).font(fid(12.3, FONT_SEMI)).color(Color32::from_rgb(238, 232, 250))).wrap());
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            let tab_btn = |ui: &mut egui::Ui, label: &str, selected: bool| -> bool {
                let text_color = Color32::WHITE;
                let fill = if selected { Color32::from_rgb(126, 70, 208) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 16) };
                ui.add(egui::Button::new(RichText::new(label).font(fid(11.8, FONT_SEMI)).color(text_color)).fill(fill).stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 36))).corner_radius(CornerRadius::same(15)).min_size(Vec2::new(0.0, 29.0))).clicked()
            };
            if tab_btn(ui, &format!("⚡ {}", tr(lang, "Juegos", "Games")), app.pulse_tab == 0) { app.pulse_tab = 0; }
            if tab_btn(ui, &format!("💡 {}", tr(lang, "Ideas", "Ideas")), app.pulse_tab == 1) { app.pulse_tab = 1; }
            ui.add_space(14.0);
            let filters = [(0, tr(lang, "Más votados", "Most voted")), (1, tr(lang, "Próximamente", "Upcoming")), (2, tr(lang, "Tus votos", "Your votes")), (3, tr(lang, "Actualizado recientemente", "Recently updated"))];
            for (f, label) in filters {
                if tab_btn(ui, label, app.pulse_tab == 0 && app.pulse_filter == f) { app.pulse_filter = f; app.pulse_tab = 0; }
            }
        });
    }

    ui.add_space(16.0);
    if app.pulse_tab == 1 {
        egui::Frame::new().fill(col(p.surface)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(16)).inner_margin(egui::Margin::same(22)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("💡").font(fid(20.0, FONT_BOLD)).color(accent));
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
    // Mission title above card
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(lang, "Gana boosts", "Earn boosts")).font(fid(17.0, FONT_BOLD)).color(Color32::WHITE));
    });
    ui.add_space(2.0);
    ui.add(egui::Label::new(RichText::new(tr(lang, "¡Completa estas misiones para obtener más Boosts!", "Complete these missions to earn more Boosts!")).font(fid(11.3, FONT_SEMI)).color(Color32::from_rgb(206, 188, 238))).wrap());
    ui.add_space(8.0);
    side_panel(ui, panel_fill, purple_border, rail_w, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(format_count(app.state.boost_balance)).font(fid(27.0, FONT_BOLD)).color(Color32::from_rgb(234, 190, 255)));
                ui.label(RichText::new("Boosts").font(fid(11.5, FONT_SEMI)).color(Color32::from_rgb(198, 176, 228)));
            });
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("+{}", app.state.pulse_votes)).font(fid(23.0, FONT_BOLD)).color(Color32::WHITE));
                    ui.label(RichText::new(tr(lang, "Ganados esta semana", "Earned this week")).font(fid(10.5, FONT_SEMI)).color(Color32::from_rgb(198, 176, 228)));
                });
            });
        });
    });
    ui.add_space(12.0);
    let today = today_key();
    let last = app.state.pulse_last_daily.strip_prefix("day-").and_then(|s| s.parse::<i64>().ok());
    let claimed = last == Some(today);
    side_panel(ui, Color32::from_rgb(36, 22, 52), purple_border, rail_w, |ui| {
        ui.label(RichText::new(tr(lang, "RECOMPENSA DIARIA", "DAILY REWARD")).font(fid(9.5, FONT_BOLD)).color(Color32::from_rgb(202, 170, 240)));
        ui.add_space(2.0);
        ui.label(RichText::new(if claimed { tr(lang, "Reclamada", "Claimed") } else { tr(lang, "Lista", "Ready") }).font(fid(17.0, FONT_BOLD)).color(Color32::WHITE));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let label = if claimed { tr(lang, "Vuelve mañana", "Come back tomorrow") } else { tr(lang, "Abrir", "Open") };
            let btn = egui::Button::new(RichText::new(format!("🎁 {label}")).font(fid(12.0, FONT_BOLD)).color(if claimed { Color32::from_rgb(190, 180, 210) } else { Color32::from_rgb(40, 16, 62) }))
                .fill(if claimed { Color32::from_rgb(62, 46, 82) } else { Color32::from_rgb(244, 176, 255) }).corner_radius(CornerRadius::same(15)).min_size(Vec2::new(140.0, 32.0));
            if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !claimed { *claim_daily = true; }
            ui.label(RichText::new(tr(lang, "+8 Boosts\nReinicio: 24 h UTC", "+8 Boosts\nReset: 24 h UTC")).font(fid(10.2, FONT_SEMI)).color(Color32::from_rgb(202, 178, 228)));
        });
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new(tr(lang, "Recompensa local de demostración; no hay servidor ni premios reales.", "Local demo reward; no server or real prizes.")).font(fid(9.8, FONT_UI)).color(Color32::from_rgb(176, 160, 204))).wrap());
    });
    ui.add_space(12.0);
    side_panel(ui, panel_fill, purple_border, rail_w, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("♨ {}", tr(lang, "RECOMPENSA DE RACHA DIARIA", "DAILY STREAK REWARD"))).font(fid(9.5, FONT_BOLD)).color(Color32::from_rgb(202, 170, 240)));
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("♨ {}", app.state.pulse_streak)).font(fid(10.5, FONT_BOLD)).color(Color32::from_rgb(234, 176, 255)));
            });
        });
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
        ui.label(RichText::new(tr(lang, "HAZ RECOMENDACIONES A TUS AMIGOS", "RECOMMEND TO YOUR FRIENDS")).font(fid(9.5, FONT_BOLD)).color(Color32::from_rgb(202, 170, 240)));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(RichText::new(tr(lang, "Invita a amigos a Crox y comparte el proyecto. En Wand la misión muestra +100 Boosts como referencia; aquí solo se copia el enlace.", "Invite friends to Crox and share the project. Wand shows +100 Boosts for reference; here only the link is copied.")).font(fid(10.6, FONT_UI)).color(Color32::from_rgb(212, 196, 236))).wrap());
        });
        ui.add_space(6.0);
        if ui.add(egui::Button::new(RichText::new(format!("📋 {}  ·  +100", tr(lang, "Copiar invitación", "Copy invite"))).font(fid(10.8, FONT_BOLD)).color(Color32::from_rgb(234, 190, 255))).fill(Color32::from_rgb(56, 36, 82)).stroke(Stroke::new(1.0_f32, purple_border)).corner_radius(CornerRadius::same(12)).min_size(Vec2::new(0.0, 29.0))).clicked() { *copy_invite = true; }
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
