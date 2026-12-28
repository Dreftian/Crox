use std::collections::BTreeMap;

use crox_core::i18n::tr;
use crox_core::model::{ClipEntry, Language};
use crox_core::theme::ThemePalette;
use egui::{Align2, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};

use crate::app::CroxApp;
use crate::ui::{accent_button, card, col, fid, FONT_BOLD, FONT_SEMI, FONT_UI};

struct CommunityItem {
    image: &'static str,
    title_es: &'static str,
    title_en: &'static str,
    game: &'static str,
    tag: &'static str,
}

const COMMUNITY: [CommunityItem; 4] = [
    CommunityItem { image: "RDR2", title_es: "Red Dead Redemption 2 — misión completada", title_en: "Red Dead Redemption 2 — mission complete", game: "Red Dead Redemption 2", tag: "#Game event" },
    CommunityItem { image: "CRIMSON", title_es: "Crimson Desert — múltiples eliminaciones", title_en: "Crimson Desert — multi elimination", game: "Crimson Desert", tag: "#Game event" },
    CommunityItem { image: "MH WILDS", title_es: "Monster Hunter Wilds — misión completada", title_en: "Monster Hunter Wilds — quest complete", game: "Monster Hunter Wilds", tag: "#Game event" },
    CommunityItem { image: "ACE COMBAT", title_es: "ACE COMBAT 7 — derribo perfecto", title_en: "ACE COMBAT 7 — perfect kill", game: "ACE COMBAT 7", tag: "#Game event" },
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
    p.circle_filled(center, radius, Color32::from_black_alpha(155));
    p.circle_stroke(center, radius, Stroke::new(1.4_f32, Color32::from_white_alpha(110)));
    let tri = vec![center + Vec2::new(-radius * 0.28, -radius * 0.42), center + Vec2::new(-radius * 0.28, radius * 0.42), center + Vec2::new(radius * 0.46, 0.0)];
    p.add(egui::Shape::convex_polygon(tri, Color32::WHITE, Stroke::NONE));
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
                if ui.button("✕").clicked() { close_clicked = true; }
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
    let img_h = card_w * 0.56;
    ui.allocate_ui_with_layout(Vec2::new(card_w, 0.0), Layout::top_down(egui::Align::Min), |ui| {
        ui.set_width(card_w);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(card_w, img_h), Sense::click());
        if let Some(tid) = app.art.highlight(idx) {
            egui::Image::new(egui::load::SizedTexture::new(tid, r.size())).fit_to_exact_size(r.size()).corner_radius(CornerRadius::same(14)).paint_at(ui, r);
        } else {
            ui.painter().rect_filled(r, 14.0, col(p.surface_alt));
        }
        ui.painter().rect_filled(r, 14.0, Color32::from_rgba_unmultiplied(0, 0, 0, 48));
        ui.painter().text(r.right_top() + Vec2::new(-10.0, 10.0), Align2::RIGHT_TOP, item.image, FontId::proportional(9.0), Color32::from_white_alpha(195));
        draw_play_button(ui, r.center(), 24.0, col(p.accent));
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { app.clips_community_preview = Some(idx); }
        ui.add_space(7.0);
        ui.add(egui::Label::new(RichText::new(tr(lang, item.title_es, item.title_en)).font(fid(13.2, FONT_SEMI)).color(col(p.text_primary))).truncate());
        ui.add_space(2.0);
        ui.label(RichText::new(format!("{} · {}", tr(lang, "Comunidad Crox", "Crox Community"), item.tag)).font(fid(11.0, FONT_UI)).color(col(p.text_muted)));
    });
}

fn thumbnail_size(w: f32, h: f32) -> Vec2 { Vec2::new(w, h) }

fn clip_thumb(app: &CroxApp, title: &str) -> Option<egui::TextureId> {
    appid_for_title(title).and_then(|id| app.art.map_bg(id).or_else(|| app.art.detail(id)))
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
    let fav_label = if clip.favorite { "★ Favorito" } else { "☆ Favorito" };
    let fav_btn = egui::Button::new(RichText::new(fav_label).font(fid(10.5, FONT_SEMI)).color(if clip.favorite { col(p.accent) } else { col(p.text_muted) })).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(82.0, 24.0));
    if ui.put(Rect::from_min_size(Pos2::new(rect.left() + 10.0, rect.bottom() - 34.0), Vec2::new(82.0, 24.0)), fav_btn).clicked() { actions.push((clip.id.clone(), ClipAction::ToggleFavorite)); }
    let del_btn = egui::Button::new(RichText::new("🗑").size(11.0).color(col(p.text_muted))).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(28.0, 24.0));
    if ui.put(Rect::from_min_size(Pos2::new(rect.right() - 35.0, rect.bottom() - 34.0), Vec2::new(28.0, 24.0)), del_btn).clicked() { actions.push((clip.id.clone(), ClipAction::Delete)); }
    let open_btn = egui::Button::new(RichText::new(tr(lang, "Ver ficha", "Details")).size(10.5).color(col(p.text_primary))).fill(col(p.surface_alt)).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(80.0, 24.0));
    if ui.put(Rect::from_min_size(Pos2::new(rect.right() - 121.0, rect.bottom() - 34.0), Vec2::new(80.0, 24.0)), open_btn).clicked() { actions.push((clip.id.clone(), ClipAction::Preview)); }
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

    // ---------- Header ----------
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(lang, "Mejores momentos", "Highlights")).font(fid(26.0, FONT_BOLD)).color(col(p.text_primary)));
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if accent_button(ui, &p, tr(lang, "+ Registrar highlight", "+ Log highlight"), Vec2::new(166.0, 34.0)) { register_manual = true; }
            if ui.add(egui::Button::new(RichText::new(tr(lang, "Abrir carpeta de capturas", "Open captures folder"))).fill(col(p.surface_alt)).corner_radius(CornerRadius::same(10))).clicked() {
                let _ = crox_process::open_folder(&app.state.settings.capture_folder, true);
            }
        });
    });
    ui.label(RichText::new(tr(lang, "Tus capturas y vídeos, organizados por juego. Popular en la comunidad, funciones de captura y registro local.", "Your captures and videos organized by game. Community favourites, capture features and local log.")).font(fid(12.0, FONT_UI)).color(col(p.text_muted)));
    ui.add_space(10.0);

    // ---------- Community row ----------
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(lang, "Popular en la comunidad", "Popular in the community")).font(fid(15.0, FONT_BOLD)).color(col(p.text_primary)));
        ui.add_space(10.0);
        ui.label(RichText::new(tr(lang, "Vistas previas de ejemplo · sin backend social", "Example previews · no social backend")).font(fid(10.8, FONT_SEMI)).color(col(p.text_muted)));
    });
    ui.add_space(8.0);
    let avail = ui.available_width();
    let comm_w = if avail >= 1120.0 { 338.0 } else if avail >= 760.0 { 286.0 } else { (avail - 16.0).max(220.0) };
    egui::ScrollArea::horizontal().id_salt("crox_clips_community_scroll").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            for idx in 0..COMMUNITY.len() {
                if idx > 0 { ui.add_space(14.0); }
                draw_community_card(ui, app, &p, lang, idx, comm_w);
            }
        });
    });
    ui.add_space(22.0);

    // ---------- Local header with search and view switch ----------
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(lang, "Tus mejores momentos", "Your highlights")).font(fid(26.0, FONT_BOLD)).color(col(p.text_primary)));
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let search_w = (ui.available_width() - 128.0).clamp(180.0, 420.0);
        let search_resp = ui.add(egui::TextEdit::singleline(&mut app.clips_search).hint_text(tr(lang, "🔍  Buscar videos, juegos o mods…", "🔍  Search videos, games or mods…")).desired_width(search_w).font(fid(13.0, FONT_UI)).margin(egui::Margin::symmetric(12, 9)));
        if search_resp.changed() { /* filtrado en vivo más abajo */ }
        if !app.clips_search.is_empty() && ui.add(egui::Button::new("✕").fill(col(p.surface_alt)).corner_radius(CornerRadius::same(16)).min_size(Vec2::new(30.0, 30.0))).clicked() { app.clips_search.clear(); }
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            let list_btn = ui.selectable_label(!app.clips_grid_view, "☰");
            if list_btn.clicked() { app.clips_grid_view = false; }
            let grid_btn = ui.selectable_label(app.clips_grid_view, "▦");
            if grid_btn.clicked() { app.clips_grid_view = true; }
        });
    });
    ui.add_space(12.0);

    // ---------- Features (collapsible, horizontal scroll) ----------
    egui::Frame::new().fill(col(p.surface)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(16)).inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("✦").font(fid(13.0, FONT_BOLD)).color(accent));
            ui.label(RichText::new(tr(lang, "Funciones de momentos destacados", "Highlight features")).font(fid(13.0, FONT_BOLD)).color(col(p.text_primary)));
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(if app.clips_features_open { "⌃" } else { "⌄" }).size(14.0)).fill(Color32::TRANSPARENT)).clicked() { app.clips_features_open = !app.clips_features_open; }
            });
        });
        if app.clips_features_open {
            ui.add_space(8.0);
            egui::ScrollArea::horizontal().id_salt("crox_clips_features_scroll").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let cards: [(&str, &str, &str, &str, [Color32; 2]); 4] = [
                        ("Captura automática", "Automatic capture", "Los mods Tier A crean un momento al activarse en una sesión real.", "Tier A mods create a highlight when activated in a real session.", [Color32::from_rgb(24, 92, 84), Color32::from_rgb(160, 196, 42)]),
                        ("Guardar highlights", "Save highlights", "Registra momentos manuales con un clic o con tus mods.", "Log manual highlights with one click or with your mods.", [Color32::from_rgb(71, 50, 132), Color32::from_rgb(204, 108, 152)]),
                        ("Tus momentos, en tu PC", "Your moments, on your device", "El registro y las capturas viven en tu equipo; sin nube ni anuncios.", "Log and captures live on your computer; no cloud or ads.", [Color32::from_rgb(34, 74, 116), Color32::from_rgb(112, 196, 224)]),
                        ("Copia de seguridad local", "Local backup", "Guarda un respaldo JSON de tu registro o abre la carpeta de capturas.", "Save a JSON backup of your log or open the captures folder.", [Color32::from_rgb(22, 60, 92), Color32::from_rgb(62, 152, 140)]),
                    ];
                    for (i, (es_t, en_t, es_d, en_d, cols)) in cards.iter().enumerate() {
                        if i > 0 { ui.add_space(12.0); }
                        let w = if avail >= 1100.0 { 286.0 } else { 238.0 };
                        let h = 132.0;
                        let (r, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                        let painter = ui.painter().clone();
                        let steps = 14;
                        for s in 0..steps {
                            let t = s as f32 / (steps - 1) as f32;
                            let c = Color32::from_rgb((cols[0].r() as f32 * (1.0 - t) + cols[1].r() as f32 * t) as u8, (cols[0].g() as f32 * (1.0 - t) + cols[1].g() as f32 * t) as u8, (cols[0].b() as f32 * (1.0 - t) + cols[1].b() as f32 * t) as u8);
                            let sr = Rect::from_min_max(Pos2::new(r.left() + w * s as f32 / steps as f32, r.top()), Pos2::new(r.left() + w * (s + 1) as f32 / steps as f32 + 1.0, r.bottom()));
                            painter.rect_filled(sr, 0.0, c);
                        }
                        painter.rect_stroke(r, 13.0, Stroke::new(1.0_f32, Color32::from_white_alpha(35)), StrokeKind::Inside);
                        painter.text(r.left_bottom() + Vec2::new(14.0, -15.0), Align2::LEFT_BOTTOM, tr(lang, es_t, en_t), FontId::proportional(14.5), Color32::from_rgb(16, 20, 22));
                        painter.text(r.left_top() + Vec2::new(14.0, 16.0), Align2::LEFT_TOP, ellipsize(tr(lang, es_d, en_d), 39), FontId::proportional(10.6), Color32::from_rgb(24, 28, 32));
                        painter.text(r.right_top() + Vec2::new(-12.0, 12.0), Align2::RIGHT_TOP, format!("0{}", i + 1), FontId::proportional(10.0), Color32::from_rgb(24, 32, 36));
                    }
                });
            });
        }
    });
    ui.add_space(14.0);

    // ---------- Filter / sort / backup toolbar ----------
    ui.horizontal_wrapped(|ui| {
        if ui.selectable_label(app.clip_tier_filter.is_none(), tr(lang, "☷ Todos", "☷ All")).clicked() { app.clip_tier_filter = None; }
        if ui.selectable_label(app.clip_tier_filter == Some('A'), "Tier A").clicked() { app.clip_tier_filter = Some('A'); }
        if ui.selectable_label(app.clip_tier_filter == Some('B'), "Tier B").clicked() { app.clip_tier_filter = Some('B'); }
        if ui.selectable_label(app.clips_favorites_only, tr(lang, "★ Favoritos", "★ Favorites")).clicked() { app.clips_favorites_only = !app.clips_favorites_only; }
        if ui.selectable_label(app.clips_group_by_game, tr(lang, "Agrupar por juego", "Group by game")).clicked() { app.clips_group_by_game = !app.clips_group_by_game; }
        if ui.selectable_label(app.clips_sort_recent, tr(lang, "Más recientes primero", "Newest first")).clicked() { app.clips_sort_recent = !app.clips_sort_recent; }
        if ui.add(egui::Button::new(RichText::new(tr(lang, "⇩ Hacer copia de seguridad de clips", "⇩ Back up highlights")).font(fid(11.5, FONT_SEMI)).color(col(p.text_primary))).fill(col(p.surface_alt)).stroke(Stroke::new(1.0_f32, col(p.border))).corner_radius(CornerRadius::same(14)).min_size(Vec2::new(0.0, 28.0))).clicked() { backup = true; }
    });
    ui.add_space(12.0);

    // ---------- Filtered clips ----------
    let needle = app.clips_search.trim().to_lowercase();
    let mut visible: Vec<&ClipEntry> = app.state.clips.iter().filter(|c| {
        (app.clip_tier_filter.is_none() || app.clip_tier_filter == Some(c.tier))
            && (!app.clips_favorites_only || c.favorite)
            && (needle.is_empty() || c.event_label.to_lowercase().contains(&needle) || c.game_title.to_lowercase().contains(&needle) || c.active_mods.iter().any(|m| m.to_lowercase().contains(&needle)) || c.created_at.to_lowercase().contains(&needle))
    }).collect();
    visible.sort_by(|a, b| if app.clips_sort_recent { b.created_at.cmp(&a.created_at) } else { a.created_at.cmp(&b.created_at) });
    if app.clips_group_by_game && !app.clips_grid_view {
        let mut groups: BTreeMap<String, Vec<&ClipEntry>> = BTreeMap::new();
        for c in visible { groups.entry(c.game_title.clone()).or_default().push(c); }
        if groups.is_empty() { card(ui, &p, |ui| { ui.label(RichText::new(tr(lang, "No hay momentos que coincidan con los filtros.", "No highlights match these filters.")).color(col(p.text_muted))); }); }
        for (game, items) in groups {
            ui.label(RichText::new(format!("{}  ·  {}", game, items.len())).font(fid(13.0, FONT_BOLD)).color(col(p.accent)));
            ui.add_space(6.0);
            for clip in items { draw_clip_row(app, ui, &p, lang, clip, &mut actions); ui.add_space(6.0); }
            ui.add_space(8.0);
        }
    } else if app.clips_grid_view {
        if visible.is_empty() {
            card(ui, &p, |ui| {
                ui.label(RichText::new(tr(lang, "No hay momentos que coincidan. Prueba a quitar filtros o pulsa «+ Registrar highlight».", "No highlights match. Clear some filters or press + Log highlight.")).color(col(p.text_muted)));
            });
        } else {
            let gap = 12.0;
            let cols = ((ui.available_width() + gap) / 260.0).floor().max(1.0) as usize;
            let card_w = ((ui.available_width() - gap * (cols - 1) as f32) / cols as f32).max(190.0);
            for chunk in visible.chunks(cols) {
                ui.horizontal_top(|ui| {
                    for (i, clip) in chunk.iter().enumerate() {
                        if i > 0 { ui.add_space(gap); }
                        draw_clip_card(app, ui, &p, lang, clip, card_w, &mut actions);
                    }
                });
                ui.add_space(gap);
            }
        }
    } else {
        if visible.is_empty() { card(ui, &p, |ui| { ui.label(RichText::new(tr(lang, "No hay momentos que coincidan con los filtros.", "No highlights match these filters.")).color(col(p.text_muted))); }); }
        for clip in visible { draw_clip_row(app, ui, &p, lang, clip, &mut actions); ui.add_space(6.0); }
    }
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
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| { if ui.button("✕").clicked() { close_preview = true; } });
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

fn acid_btn(ui: &mut egui::Ui, label: &str, p: &ThemePalette) -> bool {
    ui.add(egui::Button::new(RichText::new(label).font(fid(12.0, FONT_SEMI)).color(col(p.accent_text))).fill(col(p.accent)).corner_radius(CornerRadius::same(10)).min_size(Vec2::new(0.0, 32.0))).clicked()
}
