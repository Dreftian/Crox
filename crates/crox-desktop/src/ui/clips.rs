use std::collections::BTreeMap;

use crox_core::i18n::tr;
use crox_core::model::{ClipEntry, Language};
use crox_core::theme::ThemePalette;
use egui::{Align2, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};

use crate::app::CroxApp;
use crate::ui::{accent_button, card, col, fid, FONT_BOLD, FONT_SEMI, FONT_UI};

struct CommunityItem {
    title_es: &'static str,
    title_en: &'static str,
    game: &'static str,
    tag: &'static str,
}

const COMMUNITY: [CommunityItem; 4] = [
    CommunityItem { title_es: "Red Dead Redemption 2 — misión completada", title_en: "Red Dead Redemption 2 — mission complete", game: "Red Dead Redemption 2", tag: "#Game event" },
    CommunityItem { title_es: "Crimson Desert — múltiples eliminaciones", title_en: "Crimson Desert — multi elimination", game: "Crimson Desert", tag: "#Game event" },
    CommunityItem { title_es: "Monster Hunter Wilds — misión completada", title_en: "Monster Hunter Wilds — quest complete", game: "Monster Hunter Wilds", tag: "#Game event" },
    CommunityItem { title_es: "ACE COMBAT 7 — derribo perfecto", title_en: "ACE COMBAT 7 — perfect kill", game: "ACE COMBAT 7", tag: "#Game event" },
];

fn ellipsize(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars { s.to_string() } else { format!("{}…", s.chars().take(max_chars.saturating_sub(1)).collect::<String>()) }
}

/// Maps the fictional / local clip game title to a bundled app id so every card can show
/// artwork without loading any user file. Real video frames live on disk and are opened
/// through the captures folder.
fn appid_for_title(title: &str) -> Option<u32> {
    let t = title.to_lowercase();
    if t.contains("revelations 2") { return Some(287290); }
    if t.contains("requiem") { return Some(3764200); }
    if t.contains("revelation") { return Some(1196590); }
    if t.contains("resident evil 4") { return Some(2050650); }
    if t.contains("last of us") { return Some(2531310); }
    if t.contains("lost soul") { return Some(3378960); }
    if t.contains("solo leveling") { return Some(2373990); }
    if t.contains("monster hunter") { return Some(2246340); }
    if t.contains("final fantasy xvi") { return Some(2515020); }
    if t.contains("spider-man 2") { return Some(2651280); }
    if t.contains("miles morales") { return Some(1817190); }
    if t.contains("rebirth") { return Some(2909400); }
    if t.contains("mafia") { return Some(1030840); }
    if t.contains("village") { return Some(1196590); }
    None
}

fn draw_play_button(ui: &egui::Ui, center: Pos2, radius: f32, accent: Color32) {
    let p = ui.painter();
    p.circle_filled(center, radius, Color32::from_rgba_unmultiplied(235, 236, 240, 224));
    p.circle_stroke(center, radius, Stroke::new(1.0_f32, Color32::from_white_alpha(130)));
    let tri = vec![center + Vec2::new(-radius * 0.28, -radius * 0.42), center + Vec2::new(-radius * 0.28, radius * 0.42), center + Vec2::new(radius * 0.46, 0.0)];
    p.add(egui::Shape::convex_polygon(tri, Color32::from_rgb(24, 27, 33), Stroke::NONE));
    let _ = accent;
}

fn community_preview(app: &mut CroxApp, ctx: &egui::Context, p: &ThemePalette, lang: Language) {
    let Some(idx) = app.clips_community_preview else { return; };
    if idx >= COMMUNITY.len() { app.clips_community_preview = None; return; }
    let item = &COMMUNITY[idx];
    let screen = ctx.screen_rect();
    let close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let mut close_clicked = false;
    egui::Area::new(egui::Id::new("crox_clip_preview")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(190));
        let w = (screen.width() - 48.0).clamp(320.0, 620.0);
        let rect = Rect::from_center_size(screen.center(), Vec2::new(w, 470.0));
        ui.painter().rect_filled(rect, 18.0, col(p.surface));
        ui.painter().rect_stroke(rect, 18.0, Stroke::new(1.0_f32, col(p.border)), StrokeKind::Inside);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(18.0)));
        child.horizontal(|ui| {
            ui.label(RichText::new(tr(lang, "Vista previa comunitaria", "Community preview")).font(fid(12.0, FONT_SEMI)).color(col(p.accent)));
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("×").clicked() { close_clicked = true; }
            });
        });
        child.add_space(8.0);
        let img_size = Vec2::new(child.available_width(), (w - 36.0) * 0.43);
        let (r, _) = child.allocate_exact_size(img_size, Sense::hover());
        if let Some(tid) = app.art.highlight(idx) {
            egui::Image::new(egui::load::SizedTexture::new(tid, img_size)).fit_to_exact_size(img_size).corner_radius(CornerRadius::same(14)).paint_at(&child, r);
        }
        ui.painter().rect_filled(r, 14.0, Color32::from_rgba_unmultiplied(0, 0, 0, 75));
        draw_play_button(&child, r.center(), 30.0, col(p.accent));
        child.add_space(12.0);
        child.label(RichText::new(tr(lang, item.title_es, item.title_en)).font(fid(18.0, FONT_BOLD)).color(col(p.text_primary)));
        child.label(RichText::new(format!("{} · {}", item.game, item.tag)).font(fid(12.0, FONT_UI)).color(col(p.text_muted)));
        child.add_space(8.0);
        child.add(egui::Label::new(RichText::new(tr(lang, "Vista previa de ejemplo de la comunidad. Los vídeos comunitarios reales necesitan un backend; tus momentos locales se guardan en este equipo y se muestran más abajo.", "Illustrative community preview. Real community videos require a backend; your local highlights are stored on this device and shown below.")).font(fid(12.0, FONT_UI)).color(col(p.text_muted))).wrap());
    });
    if close || close_clicked { app.clips_community_preview = None; }
}

fn draw_community_card(ui: &mut egui::Ui, app: &mut CroxApp, p: &ThemePalette, lang: Language, idx: usize, card_w: f32) {
    let item = &COMMUNITY[idx];
    let img_h = (card_w * 0.497).round();
    ui.allocate_ui_with_layout(Vec2::new(card_w, 0.0), Layout::top_down(egui::Align::Min), |ui| {
        ui.set_width(card_w);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(card_w, img_h), Sense::click());
        if let Some(tid) = app.art.highlight(idx) {
            egui::Image::new(egui::load::SizedTexture::new(tid, r.size())).fit_to_exact_size(r.size()).corner_radius(CornerRadius::same(12)).paint_at(ui, r);
        } else {
            ui.painter().rect_filled(r, 12.0, col(p.surface_alt));
        }
        ui.painter().rect_filled(r, 12.0, Color32::from_rgba_unmultiplied(0, 0, 0, 30));
        draw_play_button(ui, r.center(), 25.0, col(p.accent));
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { app.clips_community_preview = Some(idx); }
        ui.add_space(10.0);
        let title = tr(lang, item.title_es, item.title_en);
        let (row, _) = ui.allocate_exact_size(Vec2::new(card_w, 20.0), Sense::hover());
        let av = Pos2::new(row.left() + 10.0, row.center().y);
        let avcol = [Color32::from_rgb(232, 74, 62), Color32::from_rgb(224, 168, 70), Color32::from_rgb(91, 169, 232), Color32::from_rgb(150, 115, 235)][idx % 4];
        ui.painter().circle_filled(av, 9.5, avcol);
        ui.painter().text(av, Align2::CENTER_CENTER, item.game.chars().next().unwrap_or('C').to_string(), FontId::proportional(10.5), Color32::WHITE);
        ui.painter().text(Pos2::new(row.left() + 25.0, row.center().y), Align2::LEFT_CENTER, ellipsize(title, ((card_w - 28.0) / 6.6) as usize), FontId::proportional(12.8), col(p.text_primary));
        ui.add_space(2.0);
        ui.label(RichText::new(item.tag).font(fid(11.2, FONT_SEMI)).color(col(p.text_muted)));
    });
}

fn thumbnail_size(w: f32, h: f32) -> Vec2 { Vec2::new(w, h) }

fn clip_thumb(app: &CroxApp, title: &str) -> Option<egui::TextureId> {
    appid_for_title(title).and_then(|id| app.art.row(id).or_else(|| app.art.detail(id)))
}

fn draw_clip_card(app: &CroxApp, ui: &mut egui::Ui, p: &ThemePalette, lang: Language, clip: &ClipEntry, card_w: f32, actions: &mut Vec<(String, ClipAction)>) {
    let h = 254.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(card_w, h), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 14.0, col(p.surface));
    painter.rect_stroke(rect, 14.0, Stroke::new(1.0_f32, col(p.border)), StrokeKind::Inside);
    let img_h = (card_w * 0.45).clamp(94.0, 132.0);
    let img_rect = Rect::from_min_size(rect.min + Vec2::new(8.0, 8.0), thumbnail_size(card_w - 16.0, img_h));
    if let Some(tid) = clip_thumb(app, &clip.game_title) {
        egui::Image::new(egui::load::SizedTexture::new(tid, img_rect.size())).fit_to_exact_size(img_rect.size()).corner_radius(CornerRadius::same(10)).paint_at(ui, img_rect);
    } else {
        painter.rect_filled(img_rect, 10.0, col(p.surface_alt));
        painter.text(img_rect.center(), Align2::CENTER_CENTER, "CROX", FontId::proportional(18.0), col(p.text_muted));
    }
    painter.rect_filled(img_rect, 10.0, Color32::from_rgba_unmultiplied(0, 0, 0, 46));
    let tier = if clip.tier == 'A' { col(p.accent) } else { col(p.warning) };
    painter.rect_filled(Rect::from_min_size(img_rect.min + Vec2::new(8.0, 8.0), Vec2::new(54.0, 20.0)), 6.0, Color32::from_black_alpha(170));
    painter.text(img_rect.left_top() + Vec2::new(35.0, 18.0), Align2::CENTER_CENTER, format!("TIER {}", clip.tier), FontId::proportional(10.0), tier);
    painter.circle_filled(img_rect.center(), 22.0, Color32::from_black_alpha(140));
    painter.circle_stroke(img_rect.center(), 22.0, Stroke::new(1.2_f32, Color32::from_white_alpha(130)));
    painter.text(img_rect.center(), Align2::CENTER_CENTER, "▶", FontId::proportional(16.0), Color32::WHITE);
    painter.text(img_rect.right_bottom() + Vec2::new(-9.0, -13.0), Align2::RIGHT_CENTER, format!("{}s", clip.duration_secs), FontId::proportional(10.0), Color32::from_white_alpha(220));
    let tx = rect.left() + 12.0;
    painter.text(Pos2::new(tx, img_rect.bottom() + 19.0), Align2::LEFT_CENTER, ellipsize(&clip.event_label, ((card_w - 24.0) / 7.1) as usize), FontId::proportional(13.0), col(p.text_primary));
    painter.text(Pos2::new(tx, img_rect.bottom() + 40.0), Align2::LEFT_CENTER, ellipsize(&clip.game_title, ((card_w - 24.0) / 6.4) as usize), FontId::proportional(11.2), col(p.text_muted));
    painter.text(Pos2::new(tx, img_rect.bottom() + 57.0), Align2::LEFT_CENTER, ellipsize(&clip.created_at, ((card_w - 24.0) / 5.9) as usize), FontId::proportional(10.2), col(p.text_muted));
    let mods = if clip.active_mods.is_empty() { tr(lang, "Sin mods", "No mods").to_string() } else { clip.active_mods.join(", ") };
    painter.text(Pos2::new(tx, img_rect.bottom() + 74.0), Align2::LEFT_CENTER, ellipsize(&mods, ((card_w - 24.0) / 6.1) as usize), FontId::proportional(10.2), col(p.text_muted));
    let mut card_ui = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let fav_label = if clip.favorite { "★ Favorito" } else { "☆ Favorito" };
    let fav_btn = egui::Button::new(RichText::new(fav_label).font(fid(10.5, FONT_SEMI)).color(if clip.favorite { col(p.accent) } else { col(p.text_muted) })).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(82.0, 24.0));
    if card_ui.put(Rect::from_min_size(Pos2::new(rect.left() + 10.0, rect.bottom() - 34.0), Vec2::new(82.0, 24.0)), fav_btn).clicked() { actions.push((clip.id.clone(), ClipAction::ToggleFavorite)); }
    let del_btn = egui::Button::new(RichText::new("🗑").size(11.0).color(col(p.text_muted))).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(28.0, 24.0));
    if card_ui.put(Rect::from_min_size(Pos2::new(rect.right() - 35.0, rect.bottom() - 34.0), Vec2::new(28.0, 24.0)), del_btn).clicked() { actions.push((clip.id.clone(), ClipAction::Delete)); }
    let open_btn = egui::Button::new(RichText::new(tr(lang, "Ver ficha", "Details")).size(10.5).color(col(p.text_primary))).fill(col(p.surface_alt)).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(80.0, 24.0));
    if card_ui.put(Rect::from_min_size(Pos2::new(rect.right() - 121.0, rect.bottom() - 34.0), Vec2::new(80.0, 24.0)), open_btn).clicked() { actions.push((clip.id.clone(), ClipAction::Preview)); }
}

fn draw_clip_row(app: &CroxApp, ui: &mut egui::Ui, p: &ThemePalette, lang: Language, clip: &ClipEntry, actions: &mut Vec<(String, ClipAction)>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 66.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 12.0, col(p.surface));
    painter.rect_stroke(rect, 12.0, Stroke::new(1.0_f32, col(p.border)), StrokeKind::Inside);
    let img_rect = Rect::from_min_size(rect.min + Vec2::new(9.0, 8.0), Vec2::new(86.0, 50.0));
    if let Some(tid) = clip_thumb(app, &clip.game_title) {
        egui::Image::new(egui::load::SizedTexture::new(tid, img_rect.size())).fit_to_exact_size(img_rect.size()).corner_radius(CornerRadius::same(8)).paint_at(ui, img_rect);
    } else { painter.rect_filled(img_rect, 8.0, col(p.surface_alt)); }
    let tier = if clip.tier == 'A' { col(p.accent) } else { col(p.warning) };
    painter.text(img_rect.left_top() + Vec2::new(6.0, 8.0), Align2::LEFT_CENTER, format!("TIER {}", clip.tier), FontId::proportional(9.2), tier);
    let max_chars = (((rect.width() - 300.0).max(100.0)) / 6.6) as usize;
    painter.text(Pos2::new(rect.left() + 106.0, rect.top() + 22.0), Align2::LEFT_CENTER, ellipsize(&clip.event_label, max_chars), FontId::proportional(13.2), col(p.text_primary));
    let sub = format!("{} · {} · {}s · {}", clip.game_title, clip.created_at, clip.duration_secs, if clip.active_mods.is_empty() { tr(lang, "Sin mods", "No mods").to_string() } else { clip.active_mods.join(", ") });
    painter.text(Pos2::new(rect.left() + 106.0, rect.top() + 43.0), Align2::LEFT_CENTER, ellipsize(&sub, (max_chars as f32 * 1.18) as usize), FontId::proportional(10.8), col(p.text_muted));
    let mut x = rect.right() - 10.0;
    let del = egui::Button::new(RichText::new("🗑").size(11.0)).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(28.0, 24.0));
    x -= 28.0; if ui.put(Rect::from_min_size(Pos2::new(x, rect.center().y - 12.0), Vec2::new(28.0, 24.0)), del).clicked() { actions.push((clip.id.clone(), ClipAction::Delete)); }
    let fav = egui::Button::new(RichText::new(if clip.favorite { "★" } else { "☆" }).size(13.0).color(if clip.favorite { col(p.accent) } else { col(p.text_muted) })).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(30.0, 24.0));
    x -= 36.0; if ui.put(Rect::from_min_size(Pos2::new(x, rect.center().y - 12.0), Vec2::new(30.0, 24.0)), fav).clicked() { actions.push((clip.id.clone(), ClipAction::ToggleFavorite)); }
    x -= 82.0; let open = egui::Button::new(RichText::new(tr(lang, "Ver ficha", "Details")).size(10.5)).fill(col(p.surface_alt)).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(76.0, 24.0));
    if ui.put(Rect::from_min_size(Pos2::new(x, rect.center().y - 12.0), Vec2::new(76.0, 24.0)), open).clicked() { actions.push((clip.id.clone(), ClipAction::Preview)); }
}

#[derive(Clone)]
enum ClipAction { ToggleFavorite, Delete, Preview }

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();
    let accent = col(p.accent);
    let mut actions: Vec<(String, ClipAction)> = Vec::new();
    let mut register_manual = false;
    let mut rescan = false;
    let mut backup = false;
    let mut search_go = false;
    let mut search_note: Option<(usize, String)> = None;

    ui.label(RichText::new(tr(lang, "Tus mejores momentos", "Your highlights")).font(fid(30.0, FONT_BOLD)).color(col(p.text_primary)));
    ui.add_space(12.0);
    // Search pill + Ir button + grid/list switches.
    ui.horizontal(|ui| {
        let field_w = (ui.available_width() - 176.0).clamp(170.0, 360.0);
        egui::Frame::new().fill(col(p.surface_alt)).corner_radius(CornerRadius::same(19)).inner_margin(egui::Margin::symmetric(14, 9)).show(ui, |ui| {
            ui.set_width((field_w - 28.0).max(120.0));
            ui.horizontal(|ui| {
                paint_search_icon(ui, col(p.text_muted));
                ui.add(egui::TextEdit::singleline(&mut app.clips_search).frame(false).hint_text(RichText::new(tr(lang, "Buscar vídeos", "Search videos")).font(fid(13.0, FONT_UI)).color(col(p.text_muted))).desired_width((field_w - 78.0).max(90.0)).font(fid(13.0, FONT_UI)).text_color(col(p.text_primary)));
                if !app.clips_search.is_empty() && ui.add(egui::Button::new(RichText::new("×").color(col(p.text_muted))).frame(false)).clicked() { app.clips_search.clear(); }
            });
        });
        ui.add_space(8.0);
        // Botón circular con lupa: aplica la búsqueda actual (los resultados se filtran en vivo).
        let (go_r, go_resp) = ui.allocate_exact_size(Vec2::new(38.0, 38.0), Sense::click());
        let go_hover = go_resp.hovered();
        ui.painter().circle_filled(go_r.center(), 19.0, if go_hover { col(p.surface) } else { col(p.surface_alt) });
        ui.painter().circle_stroke(go_r.center(), 18.5, Stroke::new(1.0_f32, col(p.border)));
        let ic = if go_hover { col(p.text_primary) } else { col(p.text_muted) };
        ui.painter().circle_stroke(go_r.center() + Vec2::new(-1.5, -1.5), 5.2, Stroke::new(1.7_f32, ic));
        ui.painter().line_segment([go_r.center() + Vec2::new(2.4, 2.4), go_r.center() + Vec2::new(7.0, 7.0)], Stroke::new(1.7_f32, ic));
        if go_resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tr(lang, "Buscar en tus momentos", "Search your highlights")).clicked() { search_go = true; }
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if icon_toggle_button(ui, &p, !app.clips_grid_view, false) { app.clips_grid_view = false; }
            ui.add_space(4.0);
            if icon_toggle_button(ui, &p, app.clips_grid_view, true) { app.clips_grid_view = true; }
        });
    });
    ui.add_space(14.0);
    // ---------- Features (collapsible horizontal rail with Wand artwork tiles) ----------
    egui::Frame::new().fill(col(p.surface)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(18)).inner_margin(egui::Margin::symmetric(16, 13)).show(ui, |ui| {
        ui.horizontal(|ui| {
            paint_feature_glyph(ui, col(p.text_primary));
            ui.add_space(4.0);
            ui.label(RichText::new("Features").font(fid(12.5, FONT_BOLD)).color(col(p.text_primary)));
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if chevron_toggle_button(ui, &p, app.clips_features_open) { app.clips_features_open = !app.clips_features_open; }
            });
        });
        if app.clips_features_open {
            ui.add_space(10.0);
            egui::ScrollArea::horizontal().id_salt("crox_clips_features_scroll").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    for i in 0..4 {
                        if i > 0 { ui.add_space(17.0); }
                        let (r, _) = ui.allocate_exact_size(Vec2::new(267.0, 140.0), Sense::hover());
                        if let Some(tid) = app.art.wand_clip_features.get(i).and_then(|o| o.as_ref()).map(|t| t.id()) {
                            egui::Image::new(egui::load::SizedTexture::new(tid, r.size())).fit_to_exact_size(r.size()).corner_radius(CornerRadius::same(12)).paint_at(ui, r);
                        } else {
                            ui.painter().rect_filled(r, 12.0, col(p.surface_alt));
                        }
                    }
                });
            });
        }
    });
    ui.add_space(12.0);
    // ---------- Toolbar: cápsula segmentada (Todos/Favoritos) + agrupar/ordenar + nube ----------
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
        toolbar_segmented_capsule(ui, &p, app, lang);
        ui.add_space(2.0);
        ui.label(RichText::new(tr(lang, "Agrupar por", "Group by")).font(fid(11.8, FONT_SEMI)).color(col(p.text_muted)));
        let grp_label = if app.clips_group_by_game { tr(lang, "Juego", "Game") } else { tr(lang, "Sin agrupación", "No grouping") };
        if toolbar_dropdown_pill(ui, &p, grp_label, app.clips_group_by_game) { app.clips_group_by_game = !app.clips_group_by_game; }
        ui.add_space(2.0);
        ui.label(RichText::new(tr(lang, "Ordenar por", "Sort by")).font(fid(11.8, FONT_SEMI)).color(col(p.text_muted)));
        let sort_label = if app.clips_sort_recent { tr(lang, "Más recientes primero", "Newest first") } else { tr(lang, "Más antiguos primero", "Oldest first") };
        if toolbar_dropdown_pill(ui, &p, sort_label, true) { app.clips_sort_recent = !app.clips_sort_recent; }
        ui.add_space(2.0);
        if toolbar_cloud_pill(ui, &p, tr(lang, "Hacer copia de seguridad de clips", "Back up highlights")) { backup = true; }
    });
    ui.add_space(10.0);

    // ---------- Filtered clips ----------
    let needle = app.clips_search.trim().to_lowercase();
    let mut visible: Vec<&ClipEntry> = app.state.clips.iter().filter(|c| {
        (app.clip_tier_filter.is_none() || app.clip_tier_filter == Some(c.tier))
            && (!app.clips_favorites_only || c.favorite)
            && (needle.is_empty() || c.event_label.to_lowercase().contains(&needle) || c.game_title.to_lowercase().contains(&needle) || c.active_mods.iter().any(|m| m.to_lowercase().contains(&needle)) || c.created_at.to_lowercase().contains(&needle))
    }).collect();
    visible.sort_by(|a, b| if app.clips_sort_recent { b.created_at.cmp(&a.created_at) } else { a.created_at.cmp(&b.created_at) });
    if search_go {
        search_note = Some((visible.len(), app.clips_search.trim().to_string()));
    }
    let filtered_out = !needle.is_empty() || app.clip_tier_filter.is_some() || app.clips_favorites_only;
    if visible.is_empty() {
        drop(visible);
        draw_empty_clips(app, ui, &p, lang, filtered_out, &mut register_manual);
    } else if app.clips_group_by_game {
        let mut groups: BTreeMap<String, Vec<&ClipEntry>> = BTreeMap::new();
        for c in visible { groups.entry(c.game_title.clone()).or_default().push(c); }
        for (game, items) in groups {
            let count = items.len();
            ui.horizontal(|ui| {
                let (ic, _) = ui.allocate_exact_size(Vec2::new(16.0, 18.0), Sense::hover());
                ui.painter().circle_filled(ic.left_center() + Vec2::new(6.0, 8.0), 3.2, col(p.accent));
                ui.label(RichText::new(format!("{game}  ·  {count}")).font(fid(13.2, FONT_BOLD)).color(col(p.accent)));
            });
            ui.add_space(6.0);
            if app.clips_grid_view {
                draw_clip_grid(app, ui, &p, lang, &items, &mut actions);
            } else {
                for clip in items { draw_clip_row(app, ui, &p, lang, clip, &mut actions); ui.add_space(6.0); }
            }
            ui.add_space(8.0);
        }
    } else if app.clips_grid_view {
        draw_clip_grid(app, ui, &p, lang, &visible, &mut actions);
    } else {
        for clip in visible { draw_clip_row(app, ui, &p, lang, clip, &mut actions); ui.add_space(6.0); }
    }
    ui.add_space(14.0);
    ui.add_space(14.0);
    // ---------- Community rail (below highlights, matching Wand 12.82) ----------
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(lang, "Popular en la comunidad", "Popular in the community")).font(fid(15.0, FONT_BOLD)).color(col(p.text_primary)));
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if accent_button(ui, &p, tr(lang, "+ Registrar highlight", "+ Log highlight"), Vec2::new(146.0, 30.0)) { register_manual = true; }
            if ui.add(egui::Button::new(RichText::new(tr(lang, "Abrir carpeta", "Open folder")).font(fid(11.0, FONT_SEMI)).color(col(p.text_muted))).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 28.0))).clicked() {
                let _ = crox_process::open_folder(&app.state.settings.capture_folder, true);
            }
        });
    });
    ui.add_space(12.0);
    let avail = ui.available_width();
    let comm_w = if avail >= 720.0 { 318.0 } else { (avail - 16.0).max(220.0) };
    egui::ScrollArea::horizontal().id_salt("crox_clips_community_scroll").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            for idx in 0..COMMUNITY.len() {
                if idx > 0 { ui.add_space(18.0); }
                draw_community_card(ui, app, &p, lang, idx, comm_w);
            }
        });
    });
    ui.add_space(14.0);

    // ---------- Local preview modal ----------
    let preview_id = app.clips_local_preview.clone();
    let mut close_preview = false;
    if let Some(pid) = preview_id {
        if let Some(clip) = app.state.clips.iter().find(|c| c.id == pid).cloned() {
            let ctx = ui.ctx().clone();
            let screen = ctx.screen_rect();
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { close_preview = true; }
            egui::Area::new(egui::Id::new("crox_local_clip_preview")).order(egui::Order::Foreground).fixed_pos(screen.min).show(&ctx, |ui| {
                ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(195));
                let w = (screen.width() - 48.0).clamp(320.0, 600.0);
                let h = 460.0_f32.min(screen.height() - 24.0);
                let rect = Rect::from_center_size(screen.center(), Vec2::new(w, h));
                ui.painter().rect_filled(rect, 18.0, col(p.surface));
                ui.painter().rect_stroke(rect, 18.0, Stroke::new(1.0_f32, col(p.border)), StrokeKind::Inside);
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(18.0)));
                child.horizontal(|ui| {
                    ui.label(RichText::new(format!("TIER {} · {}", clip.tier, clip.game_title)).font(fid(12.0, FONT_SEMI)).color(accent));
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| { if ui.button("×").clicked() { close_preview = true; } });
                });
                child.add_space(8.0);
                let img_size = Vec2::new(child.available_width(), (w - 36.0) * 0.42);
                let (r, _) = child.allocate_exact_size(img_size, Sense::hover());
                if let Some(tid) = clip_thumb(app, &clip.game_title) {
                    egui::Image::new(egui::load::SizedTexture::new(tid, img_size)).fit_to_exact_size(img_size).corner_radius(CornerRadius::same(14)).paint_at(&child, r);
                } else { child.painter().rect_filled(r, 14.0, col(p.surface_alt)); }
                draw_play_button(&child, r.center(), 28.0, accent);
                child.add_space(10.0);
                child.add(egui::Label::new(RichText::new(&clip.event_label).font(fid(18.0, FONT_BOLD)).color(col(p.text_primary))).wrap());
                child.add_space(5.0);
                let mods = if clip.active_mods.is_empty() { tr(lang, "Sin mods", "No mods").to_string() } else { clip.active_mods.join(", ") };
                child.add(egui::Label::new(RichText::new(format!("{} · {} · {} s\nMods: {}", clip.game_title, clip.created_at, clip.duration_secs, mods)).font(fid(12.0, FONT_UI)).color(col(p.text_muted))).wrap());
                child.add_space(8.0);
                child.add(egui::Label::new(RichText::new(tr(lang, "Momento registrado localmente por Crox (simulación de captura). El vídeo/foto real debe existir en la carpeta de capturas; Crox no graba gameplay ni lo sube a Internet.", "Highlight logged locally by Crox (capture simulation). The actual video/photo must live in the captures folder; Crox does not record gameplay or upload it.")).font(fid(11.2, FONT_UI)).color(col(p.text_muted))).wrap());
                child.add_space(10.0);
                if acid_btn(&mut child, tr(lang, "Abrir carpeta de capturas", "Open captures folder"), &p) { let _ = crox_process::open_folder(&app.state.settings.capture_folder, true); }
            });
        }
    }

    // ---------- Real files on disk ----------
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{} ({})", tr(lang, "ARCHIVOS REALES EN LA CARPETA DE CAPTURAS", "REAL FILES IN THE CAPTURES FOLDER"), app.capture_files.len())).font(fid(10.8, FONT_BOLD)).color(col(p.text_muted)));
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(tr(lang, "↻ Escanear carpeta", "↻ Rescan folder")).clicked() { rescan = true; }
        });
    });
    ui.add_space(4.0);
    if app.capture_files.is_empty() {
        card(ui, &p, |ui| { ui.add(egui::Label::new(RichText::new(tr(lang, "Sin archivos .mp4/.mkv/.webm/.png/.jpg todavía. Coloca tus clips en la carpeta de capturas o pulsa «Abrir carpeta de capturas».", "No .mp4/.mkv/.webm/.png/.jpg files yet. Drop your clips into the captures folder or press Open captures folder.")).font(fid(12.0, FONT_UI)).color(col(p.text_muted))).wrap()); });
    } else {
        let mut open_file: Option<String> = None;
        for f in app.capture_files.iter().take(12) {
            let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::hover());
            ui.painter().rect_filled(r, 10.0, col(p.surface)); ui.painter().rect_stroke(r, 10.0, Stroke::new(1.0_f32, col(p.border)), StrokeKind::Inside);
            ui.painter().text(Pos2::new(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, ellipsize(&f.name, ((r.width() - 190.0).max(60.0) / 6.6) as usize), FontId::proportional(12.0), col(p.text_primary));
            ui.painter().text(Pos2::new(r.right() - 78.0, r.center().y), Align2::RIGHT_CENTER, format!("{} · {:.1} MB", f.kind, f.size_mb), FontId::proportional(10.5), col(p.text_muted));
            let open = egui::Button::new(RichText::new(tr(lang, "Abrir", "Open")).size(10.5)).fill(col(p.surface_alt)).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(46.0, 24.0));
            if ui.put(Rect::from_min_size(Pos2::new(r.right() - 54.0, r.center().y - 12.0), Vec2::new(46.0, 24.0)), open).clicked() { open_file = Some(f.path.clone()); }
            ui.add_space(5.0);
        }
        if let Some(fp) = open_file { let _ = crox_process::open_file_default(&fp); }
    }
    ui.add_space(8.0);
    ui.label(RichText::new(format!("{}: {}", tr(lang, "Carpeta", "Folder"), app.state.settings.capture_folder)).font(fid(10.5, FONT_UI)).color(col(p.text_muted)));

    if let Some((n, q)) = search_note {
        if q.is_empty() {
            app.notify(tr(lang, "Escribe en el buscador para encontrar tus momentos por título, juego, mods o fecha.", "Type in the search box to find your highlights by title, game, mods or date."), false);
        } else if n == 0 {
            app.notify(format!("{} «{q}»", tr(lang, "Sin resultados para", "No results for")), true);
        } else {
            app.notify(format!("{n} {} «{q}»", tr(lang, "momento(s) encontrados para", "highlight(s) found for")), false);
        }
    }
    // ---------- Apply UI actions after painting ----------
    for (id, act) in actions {
        match act {
            ClipAction::ToggleFavorite => { if let Some(c) = app.state.clips.iter_mut().find(|c| c.id == id) { c.favorite = !c.favorite; app.mark_dirty(); } }
            ClipAction::Delete => { app.state.clips.retain(|c| c.id != id); app.mark_dirty(); if app.clips_local_preview.as_deref() == Some(id.as_str()) { app.clips_local_preview = None; } }
            ClipAction::Preview => { app.clips_local_preview = Some(id); }
        }
    }
    if close_preview { app.clips_local_preview = None; }
    if register_manual {
        app.trigger_clip_event("Crox", tr(lang, "Highlight manual Tier A", "Manual Tier A highlight"), 'A', vec![tr(lang, "Manual", "Manual").to_string()]);
        app.notify(tr(lang, "Momento registrado (Tier A)", "Highlight logged (Tier A)"), false);
        app.clips_local_preview = None;
    }
    if rescan { app.refresh_captures(); }
    if backup {
        let dir = crox_core::storage::state_path().parent().map(|p| p.join("backups"));
        let result = (|| -> Result<String, String> {
            let dir = dir.ok_or_else(|| "sin carpeta de datos".to_string())?;
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let path = dir.join("clips-backup.json");
            let json = serde_json::to_string_pretty(&app.state.clips).map_err(|e| e.to_string())?;
            std::fs::write(&path, json).map_err(|e| e.to_string())?;
            Ok(path.display().to_string())
        })();
        match result { Ok(path) => app.notify(format!("{}: {path}", tr(lang, "Copia de seguridad guardada", "Backup saved")), false), Err(e) => app.notify(format!("{}: {e}", tr(lang, "No se pudo guardar la copia", "Could not save backup")), true) }
    }
    community_preview(app, ui.ctx(), &p, lang);
}

fn icon_toggle_button(ui: &mut egui::Ui, p: &ThemePalette, active: bool, grid: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(36.0, 36.0), Sense::click());
    let painter = ui.painter();
    if active { painter.circle_filled(r.center(), 18.0, col(p.surface_alt)); }
    let c = if active { col(p.text_primary) } else { col(p.text_muted) };
    if grid {
        for dx in [-7.0_f32, 1.0] { for dy in [-7.0_f32, 1.0] { painter.rect_filled(Rect::from_min_size(r.center() + Vec2::new(dx, dy), Vec2::new(6.0, 6.0)), 1.5, c); } }
    } else {
        for k in -1..=1 { let y = r.center().y + k as f32 * 6.0; painter.rect_filled(Rect::from_min_size(Pos2::new(r.center().x - 8.0, y - 1.3), Vec2::new(16.0, 2.6)), 1.0, c); }
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}
fn paint_search_icon(ui: &mut egui::Ui, color: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(16.0, 17.0), Sense::hover());
    let p = ui.painter();
    p.circle_stroke(r.left_center() + Vec2::new(6.0, 7.0), 5.0, Stroke::new(1.6_f32, color));
    p.line_segment([r.left_center() + Vec2::new(10.0, 11.0), r.left_center() + Vec2::new(14.5, 15.5)], Stroke::new(1.6_f32, color));
}
fn paint_feature_glyph(ui: &mut egui::Ui, color: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::hover());
    let p = ui.painter();
    p.rect_stroke(r, 3.0, Stroke::new(1.4_f32, color), StrokeKind::Inside);
    p.rect_filled(Rect::from_center_size(r.center(), Vec2::new(6.0, 6.0)), 1.5, color);
}

fn paint_chevron(p: &egui::Painter, center: Pos2, up: bool, color: Color32) {
    // Dos segmentos explícitos (más fiable que Shape::line en todas las fuentes/backends).
    let dy = if up { -2.4_f32 } else { 2.4_f32 };
    p.line_segment([center + Vec2::new(-4.2, -dy), center + Vec2::new(0.0, dy)], Stroke::new(1.6_f32, color));
    p.line_segment([center + Vec2::new(0.0, dy), center + Vec2::new(4.2, -dy)], Stroke::new(1.6_f32, color));
}

fn chevron_toggle_button(ui: &mut egui::Ui, p: &ThemePalette, open: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(26.0, 24.0), Sense::click());
    let color = if resp.hovered() { col(p.text_primary) } else { col(p.text_muted) };
    if resp.hovered() { ui.painter().circle_filled(r.center(), 12.0, col(p.surface_alt)); }
    paint_chevron(ui.painter(), r.center(), open, color);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn toolbar_dropdown_pill(ui: &mut egui::Ui, p: &ThemePalette, text: &str, active: bool) -> bool {
    let fg = if active { col(p.text_primary) } else { col(p.text_muted) };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), fid(11.6, FONT_SEMI), fg);
    let w = (galley.size().x + 36.0).ceil();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::click());
    let fill = if active {
        col(p.surface_alt)
    } else if resp.hovered() {
        Color32::from_rgb(35, 39, 46)
    } else {
        Color32::from_rgb(27, 31, 37)
    };
    let stroke = if active { Stroke::new(1.0_f32, col(p.border)) } else { Stroke::NONE };
    ui.painter().rect(r, 16.0, fill, stroke, StrokeKind::Inside);
    ui.painter().galley(Pos2::new(r.left() + 13.0, r.center().y - galley.size().y * 0.5), galley, fg);
    paint_chevron(ui.painter(), Pos2::new(r.right() - 13.0, r.center().y), false, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn paint_cloud_icon(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    // Nube vectorial: tres círculos + base.
    p.circle_filled(c + Vec2::new(-5.2 * s, 1.4 * s), 3.6 * s, color);
    p.circle_filled(c + Vec2::new(0.0, -1.6 * s), 4.8 * s, color);
    p.circle_filled(c + Vec2::new(5.0 * s, 1.2 * s), 3.8 * s, color);
    p.rect_filled(Rect::from_min_size(c + Vec2::new(-6.0 * s, 1.0 * s), Vec2::new(12.4 * s, 4.2 * s)), 2.0 * s, color);
}

fn draw_clip_grid(app: &CroxApp, ui: &mut egui::Ui, p: &ThemePalette, lang: Language, items: &[&ClipEntry], actions: &mut Vec<(String, ClipAction)>) {
    let gap = 12.0;
    let cols = ((ui.available_width() + gap) / 260.0).floor().max(1.0) as usize;
    let card_w = ((ui.available_width() - gap * (cols - 1) as f32) / cols as f32).max(190.0);
    for chunk in items.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (i, clip) in chunk.iter().enumerate() {
                if i > 0 { ui.add_space(gap); }
                draw_clip_card(app, ui, p, lang, clip, card_w, actions);
            }
        });
        ui.add_space(gap);
    }
}

fn draw_empty_clips(app: &mut CroxApp, ui: &mut egui::Ui, p: &ThemePalette, lang: Language, filtered_out: bool, register_manual: &mut bool) {
    ui.add_space(26.0);
    let w = ui.available_width();
    ui.vertical_centered(|ui| {
        let (icon_r, _) = ui.allocate_exact_size(Vec2::new(64.0, 64.0), Sense::hover());
        let painter = ui.painter().clone();
        let c = icon_r.center();
        let has_clips = !app.state.clips.is_empty();
        if filtered_out {
            painter.circle_filled(c, 30.0, col(p.surface_alt));
            painter.circle_stroke(c + Vec2::new(-2.0, -2.0), 10.0, Stroke::new(2.4_f32, col(p.text_muted)));
            painter.line_segment([c + Vec2::new(5.0, 5.0), c + Vec2::new(13.0, 13.0)], Stroke::new(2.4_f32, col(p.text_muted)));
        } else if !app.state.settings.auto_highlight_events {
            // Icono de momento destacado: marco de vídeo con destello.
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(-2.0, 0.0), Vec2::new(40.0, 32.0)), 8.0, col(p.surface_alt));
            painter.rect_stroke(Rect::from_center_size(c + Vec2::new(-2.0, 0.0), Vec2::new(40.0, 32.0)), 8.0, Stroke::new(1.4_f32, col(p.border)), StrokeKind::Inside);
            painter.circle_filled(c + Vec2::new(-2.0, 0.0), 9.0, col(p.accent));
            painter.add(egui::Shape::convex_polygon(vec![c + Vec2::new(-4.5, -4.2), c + Vec2::new(-4.5, 4.2), c + Vec2::new(4.4, 0.0)], col(p.accent_text), Stroke::NONE));
            // Destello superior derecho
            painter.line_segment([c + Vec2::new(16.0, -16.0), c + Vec2::new(16.0, -8.0)], Stroke::new(1.8_f32, col(p.warning)));
            painter.line_segment([c + Vec2::new(12.0, -12.0), c + Vec2::new(20.0, -12.0)], Stroke::new(1.8_f32, col(p.warning)));
        } else {
            painter.circle_filled(c, 30.0, col(p.surface_alt));
            painter.rect_stroke(Rect::from_center_size(c, Vec2::new(26.0, 20.0)), 5.0, Stroke::new(1.6_f32, col(p.text_muted)), StrokeKind::Inside);
            painter.circle_filled(c, 6.0, col(p.text_muted));
        }
        ui.add_space(10.0);
        let (title, subtitle) = if filtered_out {
            (tr(lang, "No hay momentos que coincidan con esos filtros.", "No highlights match those filters."), tr(lang, "Prueba a cambiar la búsqueda, el tier o el filtro de favoritos.", "Try changing the search, tier or favorites filter."))
        } else if !app.state.settings.auto_highlight_events {
            (tr(lang, "No te pierdas los grandes momentos. Guarda los tuyos.", "Don't miss the big moments. Save your own."), tr(lang, "Activa los destacados automáticos para guardar momentos clave mientras juegas. Sin usar teclas de acceso rápido. Así no volverás a dejar escapar esos momentos especiales.", "Enable automatic highlights to save key moments while you play. Without pressing any hotkeys. That way you'll never let those special moments slip away again."))
        } else {
            (tr(lang, "Aún no tienes momentos destacados.", "You don't have any highlights yet."), tr(lang, "Cuando captures un clip con Ctrl + \\ o se detecte un evento destacado, aparecerá aquí automáticamente.", "When you capture a clip with Ctrl + \\ or a highlight event is detected, it will appear here automatically."))
        };
        ui.label(RichText::new(title).font(fid(21.0, FONT_BOLD)).color(col(p.text_primary)));
        ui.add_space(6.0);
        let max_w = 440.0_f32.min(w - 40.0);
        ui.allocate_ui_with_layout(Vec2::new(max_w, 0.0), Layout::top_down(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(RichText::new(subtitle).font(fid(12.6, FONT_SEMI)).color(col(p.text_muted))).wrap());
        });
        ui.add_space(18.0);
        if filtered_out {
            let btn = egui::Button::new(RichText::new(tr(lang, "Limpiar filtros", "Clear filters")).font(fid(12.2, FONT_BOLD)).color(col(p.text_primary))).fill(col(p.surface_alt)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(18)).min_size(Vec2::new(170.0, 36.0));
            if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                app.clips_search.clear();
                app.clip_tier_filter = None;
                app.clips_favorites_only = false;
            }
        } else if !app.state.settings.auto_highlight_events {
            let label = format!("{}  +", tr(lang, "Activar Destacados automáticos", "Enable Auto Highlights"));
            let btn = egui::Button::new(RichText::new(label).font(fid(14.0, FONT_BOLD)).color(col(p.accent_text))).fill(col(p.accent)).corner_radius(CornerRadius::same(22)).min_size(Vec2::new(280.0_f32.min(w - 40.0), 44.0));
            if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                app.state.settings.auto_highlight_events = true;
                app.mark_dirty();
                app.notify(tr(lang, "Destacados automáticos activados.", "Automatic highlights enabled."), false);
            }
        } else {
            let btn = egui::Button::new(RichText::new(tr(lang, "+ Registrar highlight", "+ Log highlight")).font(fid(12.2, FONT_BOLD)).color(col(p.accent_text))).fill(col(p.accent)).corner_radius(CornerRadius::same(18)).min_size(Vec2::new(210.0, 38.0));
            if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { *register_manual = true; }
        }
        let _ = has_clips;
    });
    ui.add_space(26.0);
}

fn toolbar_segmented_capsule(ui: &mut egui::Ui, p: &ThemePalette, app: &mut CroxApp, lang: Language) {
    let font = fid(11.6, FONT_SEMI);
    let tier_label = match app.clip_tier_filter { None => tr(lang, "Todos", "All"), Some('A') => "Tier A", Some(_) => "Tier B" };
    let fav_label = if app.clips_favorites_only { "★ Favoritos" } else { "☆ Favoritos" };
    let tw1 = ui.painter().layout_no_wrap(tier_label.to_string(), font.clone(), col(p.text_primary)).size().x;
    let tw2 = ui.painter().layout_no_wrap(fav_label.to_string(), font.clone(), col(p.text_primary)).size().x;
    let w1 = tw1 + 14.0 + 12.0 + 14.0; // texto + hueco chevron + padding
    let w2 = tw2 + 26.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w1 + w2 + 8.0, 34.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 17.0, Color32::from_rgb(27, 31, 37));
    let ptr = ui.ctx().pointer_latest_pos();
    let click = ui.ctx().input(|i| i.pointer.primary_clicked());
    let seg1 = Rect::from_min_size(Pos2::new(rect.left() + 3.0, rect.top() + 3.0), Vec2::new(w1, 28.0));
    let seg2 = Rect::from_min_size(Pos2::new(seg1.right() + 2.0, rect.top() + 3.0), Vec2::new(w2, 28.0));
    let h1 = ptr.map(|q| seg1.contains(q)).unwrap_or(false);
    let h2 = ptr.map(|q| seg2.contains(q)).unwrap_or(false);
    if h1 { painter.rect_filled(seg1, 14.0, Color32::from_rgb(36, 41, 49)); }
    if app.clip_tier_filter.is_some() || h1 {
        painter.rect_filled(seg1, 14.0, if h1 { Color32::from_rgb(48, 55, 66) } else { col(p.surface_alt) });
        painter.rect_stroke(seg1, 14.0, Stroke::new(1.0_f32, col(p.border)), StrokeKind::Inside);
    }
    if app.clips_favorites_only {
        painter.rect_filled(seg2, 14.0, col(p.surface_alt));
        painter.rect_stroke(seg2, 14.0, Stroke::new(1.0_f32, col(p.border)), StrokeKind::Inside);
    } else if h2 {
        painter.rect_filled(seg2, 14.0, Color32::from_rgb(48, 55, 66));
    }
    let c1 = if app.clip_tier_filter.is_some() || h1 { col(p.text_primary) } else { col(p.text_muted) };
    let c2 = if app.clips_favorites_only || h2 { col(p.text_primary) } else { col(p.text_muted) };
    painter.text(Pos2::new(seg1.left() + 12.0, seg1.center().y), Align2::LEFT_CENTER, tier_label, font.clone(), c1);
    paint_chevron(&painter, Pos2::new(seg1.right() - 14.0, seg1.center().y), false, c1);
    painter.text(seg2.center(), Align2::CENTER_CENTER, fav_label, font.clone(), c2);
    if click && h1 {
        app.clip_tier_filter = match app.clip_tier_filter { None => Some('A'), Some('A') => Some('B'), _ => None };
    }
    if click && h2 { app.clips_favorites_only = !app.clips_favorites_only; }
}

fn toolbar_cloud_pill(ui: &mut egui::Ui, p: &ThemePalette, text: &str) -> bool {
    let fg = col(p.text_primary);
    let font = fid(11.6, FONT_SEMI);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, fg);
    let w = (galley.size().x + 24.0 + 22.0 + 28.0).ceil();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    let hovered = resp.hovered();
    let fill = if hovered { Color32::from_rgb(39, 43, 50) } else { Color32::from_rgb(30, 34, 40) };
    let painter = ui.painter().clone();
    painter.rect_filled(r, 17.0, fill);
    paint_cloud_icon(&painter, Pos2::new(r.left() + 24.0, r.center().y + 0.5), 1.0, fg);
    painter.galley(Pos2::new(r.left() + 40.0, r.center().y - galley.size().y * 0.5), galley, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn acid_btn(ui: &mut egui::Ui, label: &str, p: &ThemePalette) -> bool {
    ui.add(egui::Button::new(RichText::new(label).font(fid(12.0, FONT_SEMI)).color(col(p.accent_text))).fill(col(p.accent)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 32.0))).clicked()
}
