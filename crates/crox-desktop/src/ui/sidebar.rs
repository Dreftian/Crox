use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Margin, Painter, Pos2, Rect, Sense, Shape, Stroke,
    Ui,
};

use crox_core::i18n::tr;

use crate::app::{CroxApp, GameTab, Route, SidebarSort};
use crate::ui::{col, fid, truncated_galley, FONT_BOLD, FONT_EXTRA, FONT_SEMI};

const TXT: Color32 = Color32::from_rgb(244, 245, 247);
const TXT_ACTIVE: Color32 = Color32::from_rgb(250, 251, 252);
const TXT_MUTED: Color32 = Color32::from_rgb(218, 222, 228);
const ACTIVE_PILL: Color32 = Color32::from_rgb(109, 112, 115);
const CTX_ACTIVE_PILL: Color32 = Color32::from_rgb(58, 62, 70);
const FOCUS_CYAN: Color32 = Color32::from_rgb(72, 214, 232);
const SIDEBAR_LINE: [u8; 3] = [109, 111, 116];
const CTX_CARD_BG: Color32 = Color32::from_rgb(45, 48, 54);

#[derive(Clone, Copy, PartialEq, Eq)]
enum NavIcon { Map, Sparkles, Bolt, Grid, Flame }

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubIcon { Sliders, Map, Clips, Chat }

#[derive(Clone)]
enum NavTarget { Route(Route), Pro }

enum SidebarAction {
    Navigate(Route),
    Pro,
    SetTab(GameTab),
    StartSession(String),
    StopSession,
    ToggleSortMenu,
}

/// 260 px sidebar. On the home and regular pages it reproduces Wand's dark navigation rail;
/// on a game page it turns into the translucent contextual rail (game switcher, play button,
/// Personalizar/Mapa/Mejores momentos/Sugerencias) with the artwork visible behind it.
pub fn render(app: &mut CroxApp, ctx: &egui::Context) {
    let context_game = if let Route::Game(id) = &app.route {
        app.state.find_game(id).cloned()
    } else {
        None
    };
    let in_game = context_game.is_some();
    // Wand solo muestra la pestaña contextual "Mapa" en sus ocho juegos con mapas.
    const MAP_GAME_IDS: &[u32] = &[3764200, 2050650, 2909400, 2651280, 1196590, 2515020, 1817190, 1030840];
    let has_map = app.state.settings.maps_enabled
        && context_game.as_ref().and_then(|g| g.steam_app_id).map(|id| MAP_GAME_IDS.contains(&id)).unwrap_or(false);
    let mut actions: Vec<SidebarAction> = Vec::new();
    let lang = app.lang();
    let mut sort_anchor: Option<Pos2> = None;
    let mut fallback_sort_anchor: Option<Pos2> = None;

    // Sidebar game list: filtered and ordered from the existing library state.
    let sidebar_games: Vec<crox_core::model::Game> = {
        let mut games: Vec<_> = app.state.games.iter()
            .filter(|g| !g.hide_in_sidebar)
            .filter(|g| !app.sidebar_hide_incompatible || !g.mods.is_empty())
            .filter(|g| !app.sidebar_favorites_only || g.favorite)
            .cloned()
            .collect();
        match app.sidebar_sort {
            SidebarSort::Recent => {
                let recent: Vec<String> = app.state.sessions.iter().rev().map(|s| s.game_id.clone()).collect();
                games.sort_by(|a, b| {
                    let pa = recent.iter().position(|id| id == &a.id).unwrap_or(usize::MAX);
                    let pb = recent.iter().position(|id| id == &b.id).unwrap_or(usize::MAX);
                    pa.cmp(&pb).then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
                });
            }
            SidebarSort::Alpha => games.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase())),
            SidebarSort::MostMods => games.sort_by(|a, b| b.mods.len().cmp(&a.mods.len()).then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))),
            SidebarSort::Default => games.sort_by(|a, b| {
                crate::app::wand_display_rank(a.steam_app_id)
                    .cmp(&crate::app::wand_display_rank(b.steam_app_id))
                    .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            }),
        }
        games
    };

    let profile = app.layout(ctx);
    let compact = profile.compact;
    let side_w = if in_game && !compact { profile.sidebar_w + 8.0 } else { profile.sidebar_w };
    egui::SidePanel::left("crox_sidebar")
        .resizable(false)
        .exact_width(side_w)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin::same(0)))
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            let origin = rect.min;
            let w = rect.width();
            let h = rect.height();
            let painter = ui.painter().clone();

            // Background: opaque gradient on regular pages; over the artwork in game mode the
            // rail is almost clear at the top and fades into the familiar dark panel below.
            let strips = 44;
            for i in 0..strips {
                let t = i as f32 / (strips - 1) as f32;
                let y0 = origin.y + h * i as f32 / strips as f32;
                let y1 = origin.y + h * (i + 1) as f32 / strips as f32;
                let color = if in_game {
                    let rgb = lerp_rgb([24, 27, 33], [29, 32, 37], (t * 1.5).min(1.0));
                    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
                } else {
                    let c = lerp_rgb([33, 36, 41], [38, 40, 46], t);
                    col(c)
                };
                painter.rect_filled(
                    Rect::from_min_max(egui::pos2(origin.x, y0), egui::pos2(origin.x + w, y1 + 0.5)),
                    0.0,
                    color,
                );
            }
            painter.rect_filled(
                Rect::from_min_max(egui::pos2(origin.x + w - 1.0, origin.y), egui::pos2(origin.x + w, origin.y + h)),
                0.0,
                if in_game { Color32::from_white_alpha(10) } else { col(SIDEBAR_LINE) },
            );

            if let Some(game) = &context_game {
                draw_context_block(app, ui, &painter, origin, w, game, compact, has_map, &mut actions);
            }

            // Primary navigation: full-size on regular pages, compact underneath the context tabs.
            let map_shift = if has_map { 29.0 } else { 0.0 };
            let (nav_top, nav_pitch, nav_row_h, nav_font) = if compact && in_game {
                (origin.y + 252.0 + map_shift, 36.0, 34.0, 13.0)
            } else if compact {
                (origin.y + 13.0, 38.0, 36.0, 13.0)
            } else if in_game {
                (origin.y + 195.0 + map_shift, 35.5, 34.0, 15.0)
            } else {
                (origin.y + 9.0, 36.0, 34.4, 15.4)
            };
            let nav: [(NavIcon, &str, NavTarget); 5] = [
                (NavIcon::Map, "Mapas", NavTarget::Route(Route::Maps)),
                (NavIcon::Sparkles, "Mejores momentos", NavTarget::Route(Route::Clips)),
                (NavIcon::Bolt, "Crox Pro", NavTarget::Pro),
                (NavIcon::Grid, "Biblioteca", NavTarget::Route(Route::Library)),
                (NavIcon::Flame, "Pulse", NavTarget::Route(Route::Queue)),
            ];
            let mut nav_row_idx = 0usize;
            for (i, (icon, label, target)) in nav.iter().enumerate() {
                if *icon == NavIcon::Map && !app.state.settings.maps_enabled {
                    continue;
                }
                let top = nav_top + nav_row_idx as f32 * nav_pitch;
                nav_row_idx += 1;
                let row = Rect::from_min_size(egui::pos2(origin.x, top), egui::vec2(w, nav_row_h));
                let resp = ui.interact(row, ui.id().with(("sidebar_nav", i)), Sense::click());
                // Explicit exact-route match so Route::Architecture and non-nav routes
                // (Home, Game, Overlay, Processes, Settings) never highlight any main item.
                let active = matches!(
                    (&app.route, target),
                    (Route::Maps, NavTarget::Route(Route::Maps))
                        | (Route::Clips, NavTarget::Route(Route::Clips))
                        | (Route::Library, NavTarget::Route(Route::Library))
                        | (Route::Queue, NavTarget::Route(Route::Queue))
                );
                let motion = app.motion_enabled();
                let ht = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), if motion { 0.16 } else { 0.0 });
                let cy = row.center().y;
                let icon_col = if active || resp.hovered() { TXT_ACTIVE } else { TXT_MUTED };
                let active_pill = if in_game { CTX_ACTIVE_PILL } else { ACTIVE_PILL };
                let icon_cutout = if active {
                    active_pill
                } else if in_game {
                    col([26, 29, 35])
                } else {
                    col([34, 37, 42])
                };
                if compact {
                    let pill = Rect::from_center_size(egui::pos2(origin.x + w * 0.5, cy), egui::vec2(42.0, 33.0));
                    if active {
                        painter.rect_filled(pill, 8.0, active_pill);
                        if !in_game { painter.rect_stroke(pill, 8.0, Stroke::new(1.2_f32, FOCUS_CYAN), egui::StrokeKind::Inside); }
                    } else if ht > 0.01 {
                        painter.rect_filled(pill, 8.0, Color32::from_white_alpha((16.0 * ht) as u8));
                    }
                    let grow = 18.0 + 2.0 * ht;
                    paint_nav_icon(&painter, *icon, Rect::from_center_size(pill.center(), egui::vec2(grow, grow)), icon_col, icon_cutout);
                } else {
                    let pill = Rect::from_min_size(egui::pos2(origin.x + 8.0, top + 2.0), egui::vec2(w - 16.0, nav_row_h - 3.6));
                    if active {
                        painter.rect_filled(pill, 8.0, active_pill);
                        if !in_game { painter.rect_stroke(pill, 8.0, Stroke::new(1.2_f32, FOCUS_CYAN), egui::StrokeKind::Inside); }
                    } else if ht > 0.01 {
                        painter.rect_filled(pill, 8.0, Color32::from_white_alpha((16.0 * ht) as u8));
                    }
                    let icon_rect = if *icon == NavIcon::Sparkles {
                        Rect::from_center_size(egui::pos2(origin.x + 33.0 + 2.0 * ht, cy), egui::vec2(18.0 + 1.6 * ht, 18.0 + 1.6 * ht))
                    } else {
                        Rect::from_center_size(egui::pos2(origin.x + 33.0 + 2.0 * ht, cy), egui::vec2(16.0 + 1.4 * ht, 16.0 + 1.4 * ht))
                    };
                    paint_nav_icon(&painter, *icon, icon_rect, icon_col, icon_cutout);
                    let label_col = if active || resp.hovered() { TXT_ACTIVE } else { TXT_MUTED };
                    let label_galley = truncated_galley(&painter, label, fid(nav_font, FONT_BOLD), label_col, (w - 64.0).max(80.0));
                    painter.galley(egui::pos2(origin.x + 52.0, cy - label_galley.size().y * 0.5), label_galley, label_col);
                    if *icon == NavIcon::Flame && w >= 256.0 {
                        let gift_c = egui::pos2(origin.x + w - 35.5, cy);
                        paint_gift(&painter, gift_c);
                        let gift_resp = ui.interact(Rect::from_center_size(gift_c, egui::vec2(26.0, 26.0)), ui.id().with("sidebar_gift"), Sense::hover());
                        gift_resp.on_hover_text(tr(lang, "¡Caja de recompensas lista!", "Reward box ready!"));
                    }
                }
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    match target {
                        NavTarget::Route(r) => actions.push(SidebarAction::Navigate(r.clone())),
                        NavTarget::Pro => actions.push(SidebarAction::Pro),
                    }
                }
            }

            // "MIS JUEGOS  N" header with book glyph and sort / rescan button.
            let header_cy = origin.y + if compact { if in_game { 449.0 + map_shift } else { 231.0 } } else if in_game { 398.0 + map_shift } else { 217.0 };
            fallback_sort_anchor = Some(if compact {
                egui::pos2(origin.x + w * 0.5, header_cy)
            } else {
                egui::pos2(origin.x + w - 39.0, header_cy - 0.5)
            });
            let sidebar_count = sidebar_games.len();
            if compact {
                let sort_rect = Rect::from_center_size(egui::pos2(origin.x + w * 0.5, header_cy), egui::vec2(40.0, 28.0));
                let sort_resp = ui.interact(sort_rect, ui.id().with("sidebar_sort"), Sense::click());
                if sort_resp.hovered() { painter.circle_filled(sort_rect.center(), 15.0, Color32::from_white_alpha(14)); }
                paint_book_icon(&painter, Rect::from_center_size(sort_rect.center(), egui::vec2(19.0, 13.0)), TXT);
                if sort_resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tr(lang, "Ordenación y filtros de la barra lateral", "Sidebar sorting and filters")).clicked() {
                    sort_anchor = Some(sort_rect.center());
                    actions.push(SidebarAction::ToggleSortMenu);
                }
            } else {
                let icon_x = origin.x + 24.0;
                paint_book_icon(&painter, Rect::from_min_size(egui::pos2(icon_x, header_cy - 5.5), egui::vec2(17.5, 11.0)), TXT);
                let header_title = painter.layout_no_wrap("MIS JUEGOS".to_owned(), fid(11.1, FONT_BOLD), TXT);
                let title_w = header_title.size().x;
                painter.text(egui::pos2(origin.x + 52.0, header_cy + 0.2), Align2::LEFT_CENTER, "MIS JUEGOS", fid(11.1, FONT_BOLD), TXT);
                painter.text(egui::pos2(origin.x + 52.0 + title_w + 7.0, header_cy + 0.2), Align2::LEFT_CENTER, format!("{}", sidebar_count), fid(10.8, FONT_SEMI), TXT);
                let sort_rect = Rect::from_center_size(egui::pos2(origin.x + w - 39.0, header_cy - 0.5), egui::vec2(30.0, 24.0));
                let sort_resp = ui.interact(sort_rect, ui.id().with("sidebar_sort"), Sense::click());
                if sort_resp.hovered() { painter.circle_filled(sort_rect.center(), 11.0, Color32::from_white_alpha(14)); }
                paint_sort_icon(&painter, sort_rect.center());
                if sort_resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tr(lang, "Ordenación y filtros de la barra lateral", "Sidebar sorting and filters")).clicked() {
                    sort_anchor = Some(sort_rect.center());
                    actions.push(SidebarAction::ToggleSortMenu);
                }
            }

            // Live installed library (Steam + Epic + custom .exe entries), scrollable when tall or populated.
            let row_h = if in_game { 30.75_f32 } else { 32.0_f32 };
            let list_top = origin.y + if compact { if in_game { 465.0 + map_shift } else { 249.0 } } else if in_game { 414.0 + map_shift } else { 237.0 };
            let list_h = (origin.y + h - list_top - 2.0).max(0.0);
            if list_h >= row_h * 0.8 {
                let list_rect = Rect::from_min_size(egui::pos2(origin.x, list_top), egui::vec2(w, list_h));
                ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
                    ui.set_clip_rect(list_rect.intersect(ui.clip_rect()));
                    let vis = egui::scroll_area::ScrollBarVisibility::AlwaysHidden;
                    egui::ScrollArea::vertical().id_salt("crox_sidebar_games_scroll").auto_shrink([false, false]).scroll_bar_visibility(vis).show(ui, |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                        let child_painter = ui.painter().clone();
                        for game in &sidebar_games {
                            let (row, resp) = ui.allocate_exact_size(egui::vec2(w, row_h), Sense::click());
                            let selected = matches!(&app.route, Route::Game(cur) if cur == &game.id);
                            let motion = app.motion_enabled();
                            let ht = child_painter.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), if motion { 0.15 } else { 0.0 });
                            let cy = row.center().y;
                            let pill = if compact {
                                Rect::from_center_size(row.center(), egui::vec2(42.0, row_h - 4.0))
                            } else {
                                Rect::from_min_size(egui::pos2(row.left() + 8.0, row.top() + 2.0), egui::vec2(w - 16.0, row_h - 4.0))
                            };
                            if selected {
                                let row_pill = if in_game { CTX_ACTIVE_PILL } else { ACTIVE_PILL };
                                child_painter.rect_filled(pill, 7.0, row_pill);
                                if !in_game { child_painter.rect_stroke(pill, 7.0, Stroke::new(1.2_f32, FOCUS_CYAN), egui::StrokeKind::Inside); }
                            } else if ht > 0.01 {
                                child_painter.rect_filled(pill, 7.0, Color32::from_white_alpha((16.0 * ht) as u8));
                            }
                            let icon_rect = if compact { Rect::from_center_size(row.center(), egui::vec2(24.0, 24.0)) } else { Rect::from_center_size(egui::pos2(origin.x + 33.0 + 2.0 * ht, cy), egui::vec2(20.0 + 1.4 * ht, 20.0 + 1.4 * ht)) };
                            let tex = game.steam_app_id.and_then(|id| app.art.icon(id).or_else(|| app.art.row(id)));
                            if let Some(tid) = tex {
                                egui::Image::new(egui::load::SizedTexture::new(tid, icon_rect.size()))
                                    .fit_to_exact_size(icon_rect.size())
                                    .corner_radius(CornerRadius::same(if compact { 5 } else { 4 }))
                                    .paint_at(ui, icon_rect);
                            } else {
                                child_painter.rect_filled(icon_rect, 4.0, col(game.accent_rgb));
                                let initial = game.title.chars().next().unwrap_or('C').to_string();
                                child_painter.text(icon_rect.center(), Align2::CENTER_CENTER, initial, fid(11.0, FONT_BOLD), Color32::WHITE);
                            }
                            if !compact {
                                let font = fid(if in_game { 13.5 } else { 13.75 }, FONT_SEMI);
                                let mut max_w = if game.title == "The Last of Us Part II Remastered" { 190.0 } else { w - 69.5 };
                                if selected && in_game { max_w = w - 86.0; }
                                let label_col = if selected || resp.hovered() { TXT_ACTIVE } else { TXT_MUTED };
                                let galley = truncated_galley(&child_painter, &game.title, font, label_col, max_w);
                                child_painter.galley(egui::pos2(row.left() + 52.0, cy - galley.size().y * 0.5), galley, label_col);
                                if selected && in_game {
                                    for dx in [-4.0_f32, 0.0, 4.0] {
                                        child_painter.circle_filled(egui::pos2(row.left() + w - 24.0 + dx, cy), 1.4, TXT_ACTIVE);
                                    }
                                }
                            }
                            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                actions.push(SidebarAction::Navigate(Route::Game(game.id.clone())));
                            }
                        }
                    });
                });
            }
        });

    let toggled_sort = actions.iter().any(|a| matches!(a, SidebarAction::ToggleSortMenu));
    for action in actions {
        match action {
            SidebarAction::Navigate(route) => { app.show_sidebar_sort_menu = false; app.navigate(route); }
            SidebarAction::Pro => { app.show_sidebar_sort_menu = false; app.show_pro_modal = true; }
                SidebarAction::SetTab(tab) => {
                if let Route::Game(id) = &app.route {
                    if tab == GameTab::Map { app.selected_map_game = id.clone(); }
                }
                app.game_tab = tab;
            }
            SidebarAction::StartSession(id) => app.start_session(&id),
            SidebarAction::StopSession => app.stop_session(),
            SidebarAction::ToggleSortMenu => {
                app.show_sidebar_sort_menu = !app.show_sidebar_sort_menu;
                if app.show_sidebar_sort_menu {
                    app.show_help_menu = false; app.show_remote_pro_card = false;
                    app.show_notifications_popover = false; app.show_profile_menu = false;
                    app.show_search_overlay = false;
                }
            }
        }
    }
    if app.show_sidebar_sort_menu {
        if let Some(anchor) = sort_anchor.or(fallback_sort_anchor) {
            render_sidebar_sort_menu(app, ctx, anchor, toggled_sort);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_context_block(
    app: &CroxApp,
    ui: &mut Ui,
    painter: &Painter,
    origin: Pos2,
    w: f32,
    game: &crox_core::model::Game,
    compact: bool,
    has_map: bool,
    actions: &mut Vec<SidebarAction>,
) {
    if compact {
        let cx = origin.x + w * 0.5;
        let icon_rect = Rect::from_center_size(egui::pos2(cx, origin.y + 32.0), egui::vec2(36.0, 36.0));
        let tex = game.steam_app_id.and_then(|id| app.art.icon(id).or_else(|| app.art.row(id)));
        if let Some(tid) = tex {
            egui::Image::new(egui::load::SizedTexture::new(tid, icon_rect.size()))
                .fit_to_exact_size(icon_rect.size())
                .corner_radius(CornerRadius::same(7))
                .paint_at(ui, icon_rect);
        } else {
            painter.rect_filled(icon_rect, 7.0, col(game.accent_rgb));
            let initial = game.title.chars().next().unwrap_or('C').to_string();
            painter.text(icon_rect.center(), Align2::CENTER_CENTER, initial, fid(17.0, FONT_BOLD), Color32::WHITE);
        }
        let is_session = app.active_session.as_ref().map(|s| s.game_id == game.id).unwrap_or(false);
        let play_c = egui::pos2(cx, origin.y + 80.0);
        let play_resp = ui.interact(Rect::from_center_size(play_c, egui::vec2(34.0, 34.0)), ui.id().with("sidebar_ctx_play"), Sense::click());
        painter.circle_filled(play_c, 15.5, if play_resp.hovered() { Color32::WHITE } else { Color32::from_rgb(242, 244, 247) });
        let ink = Color32::from_rgb(23, 26, 31);
        if is_session {
            painter.rect_filled(Rect::from_center_size(play_c, egui::vec2(9.0, 9.0)), 1.5, ink);
        } else {
            painter.add(Shape::convex_polygon(vec![play_c + egui::vec2(-3.6, -5.8), play_c + egui::vec2(-3.6, 5.8), play_c + egui::vec2(5.8, 0.0)], ink, Stroke::NONE));
        }
        if play_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            if is_session { actions.push(SidebarAction::StopSession); } else { actions.push(SidebarAction::StartSession(game.id.clone())); }
        }
        let tabs: [(GameTab, SubIcon, f32); 4] = [
            (GameTab::Customize, SubIcon::Sliders, 0.0),
            (GameTab::Map, SubIcon::Map, 38.0),
            (GameTab::Clips, SubIcon::Clips, 76.0),
            (GameTab::Tools, SubIcon::Chat, 114.0),
        ];
        for (i, (tab, icon, off)) in tabs.iter().enumerate() {
            let cy = origin.y + 116.0 + off;
            let pill = Rect::from_center_size(egui::pos2(cx, cy), egui::vec2(44.0, 32.0));
            let resp = ui.interact(pill, ui.id().with(("sidebar_subtab_compact", i)), Sense::click());
            let selected = app.game_tab == *tab || (*tab == GameTab::Tools && app.game_tab == GameTab::Sessions);
            if selected { painter.rect_filled(pill, 8.0, CTX_ACTIVE_PILL); }
            else if resp.hovered() { painter.rect_filled(pill, 8.0, Color32::from_white_alpha(16)); }
            let cutout = if selected { CTX_ACTIVE_PILL } else { col([26, 29, 35]) };
            paint_sub_icon(painter, *icon, Rect::from_center_size(pill.center(), egui::vec2(19.0, 19.0)), if selected || resp.hovered() { TXT_ACTIVE } else { TXT_MUTED }, cutout);
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() { actions.push(SidebarAction::SetTab(*tab)); }
        }
        return;
    }
    let row_cy = origin.y + 47.0;
    // Tarjeta translúcida del juego activo (como la barra contextual de Wand).
    let card_h = if has_map { 199.0 } else { 170.0 };
    let card_rect = Rect::from_min_size(egui::pos2(origin.x + 2.0, origin.y + 4.0), egui::vec2(w - 10.0, card_h));
    painter.rect_filled(card_rect, 10.0, CTX_CARD_BG);
    painter.rect_stroke(card_rect, 10.0, Stroke::new(1.0_f32, Color32::from_white_alpha(14)), egui::StrokeKind::Inside);
    let icon_rect = Rect::from_min_size(egui::pos2(origin.x + 23.0, row_cy - 12.0), egui::vec2(24.0, 24.0));
    let tex = game.steam_app_id.and_then(|id| app.art.icon(id).or_else(|| app.art.row(id)));
    if let Some(tid) = tex {
        egui::Image::new(egui::load::SizedTexture::new(tid, icon_rect.size()))
            .fit_to_exact_size(icon_rect.size())
            .corner_radius(CornerRadius::same(5))
            .paint_at(ui, icon_rect);
    } else {
        painter.rect_filled(icon_rect, 5.0, col(game.accent_rgb));
        let initial = game.title.chars().next().unwrap_or('C').to_string();
        painter.text(icon_rect.center(), Align2::CENTER_CENTER, initial, fid(13.0, FONT_BOLD), Color32::WHITE);
    }
    let title_galley = truncated_galley(painter, &game.title, fid(14.6, FONT_BOLD), TXT, 94.0);
    painter.galley(egui::pos2(origin.x + 54.0, row_cy - title_galley.size().y * 0.5 - 0.5), title_galley, TXT);

    // Botón circular "...".
    let dots_c = egui::pos2(origin.x + w - 88.0, row_cy);
    let dots_rect = Rect::from_center_size(dots_c, egui::vec2(28.0, 28.0));
    let dots_resp = ui.interact(dots_rect, ui.id().with("sidebar_ctx_dots"), Sense::click());
    painter.circle_filled(dots_c, 14.0, Color32::from_white_alpha(if dots_resp.hovered() { 72 } else { 50 }));
    for dx in [-4.0_f32, 0.0, 4.0] { painter.circle_filled(dots_c + egui::vec2(dx, 0.0), 1.4, TXT); }
    if dots_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() { actions.push(SidebarAction::SetTab(GameTab::Tools)); }

    // Botón circular blanco de Jugar / Detener.
    let is_session = app.active_session.as_ref().map(|s| s.game_id == game.id).unwrap_or(false);
    let play_c = egui::pos2(origin.x + w - 42.0, row_cy);
    let play_rect = Rect::from_center_size(play_c, egui::vec2(34.0, 34.0));
    let play_resp = ui.interact(play_rect, ui.id().with("sidebar_ctx_play"), Sense::click());
    painter.circle_filled(play_c, 15.5, if play_resp.hovered() { Color32::from_rgb(255, 255, 255) } else { Color32::from_rgb(242, 244, 247) });
    let ink = Color32::from_rgb(23, 26, 31);
    if is_session {
        painter.rect_filled(Rect::from_center_size(play_c, egui::vec2(9.0, 9.0)), 1.5, ink);
    } else {
        painter.add(Shape::convex_polygon(vec![play_c + egui::vec2(-3.6, -5.8), play_c + egui::vec2(-3.6, 5.8), play_c + egui::vec2(5.8, 0.0)], ink, Stroke::NONE));
    }
    if play_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        if is_session { actions.push(SidebarAction::StopSession); } else { actions.push(SidebarAction::StartSession(game.id.clone())); }
    }

    // Subnavegación contextual: Mapa solo aparece en los juegos con mapas compatibles.
    let mut tabs: Vec<(GameTab, &str, SubIcon, bool, f32, f32)> = vec![(GameTab::Customize, "Personalizar", SubIcon::Sliders, false, 68.0, 31.0)];
        if has_map { tabs.push((GameTab::Map, "Mapa", SubIcon::Map, false, 99.5, 27.0)); }
    let base = if has_map { 131.0 } else { 99.5 };
    tabs.push((GameTab::Clips, "Mejores momentos", SubIcon::Clips, true, base, 27.0));
    tabs.push((GameTab::Tools, "Sugerencias", SubIcon::Chat, true, base + 32.0, 27.0));
    for (i, (tab, label, icon, is_new, top_off, row_h)) in tabs.iter().enumerate() {
        let top = origin.y + *top_off;
        let row = Rect::from_min_size(egui::pos2(origin.x + 14.0, top), egui::vec2(w - 26.0, *row_h));
        let resp = ui.interact(row, ui.id().with(("sidebar_subtab", i)), Sense::click());
        let selected = app.game_tab == *tab || (*tab == GameTab::Tools && app.game_tab == GameTab::Sessions);
        if selected {
            painter.rect_filled(row, 8.0, CTX_ACTIVE_PILL);
        } else if resp.hovered() {
            painter.rect_filled(row, 8.0, Color32::from_white_alpha(16));
        }
        let cy = row.center().y;
        let icon_rect = Rect::from_min_size(egui::pos2(origin.x + 25.0, cy - 8.0), egui::vec2(16.0, 16.0));
        let row_fg = if selected || resp.hovered() { TXT_ACTIVE } else { TXT_MUTED };
        let cutout = if selected { CTX_ACTIVE_PILL } else { CTX_CARD_BG };
        paint_sub_icon(painter, *icon, icon_rect, row_fg, cutout);
        let narrow = w < 256.0;
        let font = fid(if i == 0 { 15.0 } else { 14.2 }, FONT_BOLD);
        painter.text(egui::pos2(origin.x + 52.0, cy + 0.2), Align2::LEFT_CENTER, *label, font.clone(), row_fg);
        if *is_new {
            let label_w = painter.layout_no_wrap((*label).to_owned(), font.clone(), TXT).size().x;
            let bw = if narrow { 42.0 } else { 47.0 };
            let bh = if narrow { 14.5 } else { 16.0 };
            let badge_rect = Rect::from_min_size(egui::pos2(origin.x + 52.0 + label_w + if narrow { 5.0 } else { 8.0 }, cy - bh * 0.5), egui::vec2(bw, bh));
            painter.rect_filled(badge_rect, 4.0, Color32::from_rgb(92, 95, 102));
            painter.text(badge_rect.center(), Align2::CENTER_CENTER, "NUEVO", fid(if narrow { 8.0 } else { 8.1 }, FONT_EXTRA), Color32::from_rgb(246, 247, 249));
        }
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() { actions.push(SidebarAction::SetTab(*tab)); }
    }
}

fn paint_sub_icon(painter: &Painter, icon: SubIcon, r: Rect, color: Color32, cutout_bg: Color32) {
    let x = r.left();
    let y = r.top();
    let p = |dx: f32, dy: f32| egui::pos2(x + dx, y + dy);
    match icon {
        SubIcon::Sliders => {
            for (dy, knob) in [(3.2_f32, 12.0_f32), (8.0, 5.0), (12.8, 10.0)] {
                painter.line_segment([p(0.5, dy), p(15.5, dy)], Stroke::new(2.0_f32, color));
                painter.circle_filled(p(knob, dy), 2.4, color);
            }
        }
        SubIcon::Map => {
            for pts in [
                vec![p(0.2, 2.3), p(5.7, 0.8), p(5.7, 13.2), p(0.2, 14.8)],
                vec![p(6.25, 0.5), p(9.8, 2.5), p(9.8, 15.5), p(6.25, 13.5)],
                vec![p(10.35, 2.5), p(15.8, 0.8), p(15.8, 13.2), p(10.35, 14.8)],
            ] {
                painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
            }
        }
        SubIcon::Clips => {
            painter.rect_filled(Rect::from_min_size(p(0.8, 0.8), egui::vec2(10.2, 10.0)), 2.4, color);
            painter.rect_filled(Rect::from_min_size(p(4.4, 4.2), egui::vec2(11.4, 11.4)), 3.0, color);
            painter.add(Shape::convex_polygon(vec![p(8.0, 7.2), p(8.0, 12.6), p(12.4, 9.9)], cutout_bg, Stroke::NONE));
        }
        SubIcon::Chat => {
            painter.rect_filled(Rect::from_min_size(p(0.5, 1.0), egui::vec2(15.0, 11.5)), 3.4, color);
            painter.add(Shape::convex_polygon(vec![p(3.2, 11.0), p(2.0, 15.2), p(6.8, 12.0)], color, Stroke::NONE));
            for dx in [4.6_f32, 8.0, 11.4] {
                painter.circle_filled(p(dx, 6.8), 1.35, cutout_bg);
            }
        }
    }
}

fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

fn paint_nav_icon(painter: &Painter, kind: NavIcon, r: Rect, color: Color32, bg: Color32) {
    let x = r.left();
    let y = r.top();
    let p = |dx: f32, dy: f32| egui::pos2(x + dx, y + dy);
    match kind {
        NavIcon::Map => {
            for pts in [
                vec![p(0.2, 2.3), p(5.7, 0.8), p(5.7, 13.2), p(0.2, 14.8)],
                vec![p(6.25, 0.5), p(9.8, 2.5), p(9.8, 15.5), p(6.25, 13.5)],
                vec![p(10.35, 2.5), p(15.8, 0.8), p(15.8, 13.2), p(10.35, 14.8)],
            ] {
                painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
            }
        }
        NavIcon::Sparkles => {
            painter.rect_filled(Rect::from_min_size(p(0.8, 0.8), egui::vec2(10.2, 10.0)), 2.4, color);
            painter.rect_filled(Rect::from_min_size(p(4.4, 4.2), egui::vec2(13.0, 13.0)), 3.4, bg);
            painter.rect_filled(Rect::from_min_size(p(5.4, 5.2), egui::vec2(11.0, 11.0)), 2.8, color);
            painter.add(Shape::convex_polygon(vec![p(8.3, 7.5), p(8.3, 13.7), p(13.0, 10.6)], bg, Stroke::NONE));
        }
        NavIcon::Bolt => {
            painter.add(Shape::convex_polygon(vec![p(12.1, -1.0), p(1.7, 9.3), p(8.8, 9.3)], color, Stroke::NONE));
            painter.add(Shape::convex_polygon(vec![p(8.8, 4.8), p(3.8, 17.0), p(14.5, 4.8)], color, Stroke::NONE));
        }
        NavIcon::Grid => {
            for (dx, dy) in [(0.3, 0.3), (8.3, 0.3), (0.3, 8.3), (8.3, 8.3)] {
                painter.rect_filled(Rect::from_min_size(p(dx, dy), egui::vec2(7.4, 7.4)), 1.9, color);
            }
        }
        NavIcon::Flame => {
            painter.circle_filled(p(8.5, 10.8), 5.1, color);
            painter.circle_filled(p(4.7, 10.2), 2.5, color);
            painter.add(Shape::convex_polygon(vec![p(8.9, 0.2), p(4.7, 10.0), p(12.7, 8.8)], color, Stroke::NONE));
            painter.circle_filled(p(6.0, 11.4), 1.7, bg);
            painter.add(Shape::convex_polygon(vec![p(6.0, 8.0), p(4.9, 11.4), p(7.2, 11.4)], bg, Stroke::NONE));
        }
    }
}

fn paint_gift(painter: &Painter, c: Pos2) {
    let s = Stroke::new(1.7_f32, TXT);
    let box_rect = Rect::from_min_size(c + egui::vec2(-6.0, -3.0), egui::vec2(12.0, 10.0));
    painter.rect_stroke(box_rect, 1.5, s, egui::StrokeKind::Inside);
    painter.line_segment([c + egui::vec2(-7.0, -3.0), c + egui::vec2(7.0, -3.0)], s);
    painter.line_segment([c + egui::vec2(0.0, -3.0), c + egui::vec2(0.0, 7.0)], s);
    painter.circle_stroke(c + egui::vec2(-2.2, -5.0), 2.0, s);
    painter.circle_stroke(c + egui::vec2(2.2, -5.0), 2.0, s);
}

fn paint_book_icon(painter: &Painter, r: Rect, color: Color32) {
    let w = r.width();
    let h = r.height();
    let gap = 1.1_f32;
    let page_w = (w - gap) * 0.5;
    painter.rect_filled(
        Rect::from_min_size(r.min, egui::vec2(page_w, h)),
        CornerRadius { nw: 2, ne: 0, sw: 2, se: 3 },
        color,
    );
    painter.rect_filled(
        Rect::from_min_size(r.min + egui::vec2(page_w + gap, 0.0), egui::vec2(page_w, h)),
        CornerRadius { nw: 0, ne: 2, sw: 3, se: 2 },
        color,
    );
}

fn paint_sort_icon(painter: &Painter, c: Pos2) {
    let s = Stroke::new(2.0_f32, Color32::from_rgb(236, 238, 242));
    painter.line_segment([c + egui::vec2(-3.3, 6.0), c + egui::vec2(-3.3, -6.0)], s);
    painter.line_segment([c + egui::vec2(-6.0, -3.0), c + egui::vec2(-3.3, -6.0)], s);
    painter.line_segment([c + egui::vec2(-0.6, -3.0), c + egui::vec2(-3.3, -6.0)], s);
    painter.line_segment([c + egui::vec2(3.3, -6.0), c + egui::vec2(3.3, 6.0)], s);
    painter.line_segment([c + egui::vec2(0.6, 3.0), c + egui::vec2(3.3, 6.0)], s);
    painter.line_segment([c + egui::vec2(6.0, 3.0), c + egui::vec2(3.3, 6.0)], s);
}

/// Wand-style "Ordenación y filtros de la barra lateral" popover opened by the swap_vert button.
fn render_sidebar_sort_menu(app: &mut CroxApp, ctx: &egui::Context, anchor: Pos2, just_opened: bool) {
    let lang = app.lang();
    let screen = ctx.screen_rect();
    let width = 272.0_f32;
    let height = 292.0_f32;
    let x = (anchor.x - width + 22.0).clamp(10.0, (screen.right() - width - 10.0).max(10.0));
    let y = (anchor.y + 18.0).clamp(64.0, (screen.bottom() - height - 10.0).max(64.0));
    let mut close = false;
    if !just_opened {
        egui::Area::new(egui::Id::new("crox_sidebar_sort_backdrop"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::ZERO)
            .fade_in(false)
            .show(ctx, |ui| {
                if ui.allocate_rect(screen, Sense::click()).clicked() { close = true; }
            });
    }
    let mut new_sort: Option<SidebarSort> = None;
    let mut toggle_fav = false;
    let mut toggle_hide = false;
    egui::Area::new(egui::Id::new("crox_sidebar_sort_menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, y))
        .fade_in(false)
        .show(ctx, |ui| {
            let (panel, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
            let p = ui.painter().clone();
            p.rect_filled(panel.translate(egui::vec2(0.0, 10.0)), 16.0, Color32::from_black_alpha(96));
            p.rect_filled(panel, 12.0, Color32::from_rgb(48, 51, 58));
            p.rect_stroke(panel, 12.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 34)), egui::StrokeKind::Inside);
            let left = panel.left() + 8.0;
            let row_w = width - 16.0;
            let mut yy = panel.top() + 10.0;
            p.text(Pos2::new(left + 8.0, yy + 8.0), Align2::LEFT_CENTER, tr(lang, "ORDENAR", "SORT BY"), fid(10.2, FONT_BOLD), Color32::from_rgb(164, 168, 176));
            yy += 22.0;
            let sorts: [(SidebarSort, &str); 4] = [
                (SidebarSort::Recent, tr(lang, "Jugados recientemente", "Recently played")),
                (SidebarSort::Alpha, tr(lang, "Alfabético (A–Z)", "Alphabetical (A–Z)")),
                (SidebarSort::Default, tr(lang, "Ranking de Crox", "Crox ranking")),
                (SidebarSort::MostMods, tr(lang, "Más mods primero", "Most mods first")),
            ];
            for (i, (sort, label)) in sorts.iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(left, yy), egui::vec2(row_w, 34.0));
                let resp = ui.interact(r, ui.id().with(("sidebar_sort_row", i)), Sense::click());
                let selected = app.sidebar_sort == *sort;
                if selected {
                    p.rect_filled(r, 8.0, ACTIVE_PILL);
                    p.rect_stroke(r, 8.0, Stroke::new(1.2_f32, FOCUS_CYAN), egui::StrokeKind::Inside);
                } else if resp.hovered() {
                    p.rect_filled(r, 8.0, Color32::from_white_alpha(16));
                }
                let c = Pos2::new(r.left() + 18.0, r.center().y);
                p.circle_stroke(c, 7.0, Stroke::new(1.4_f32, if selected { Color32::WHITE } else { Color32::from_rgb(188, 192, 200) }));
                if selected { p.circle_filled(c, 3.4, FOCUS_CYAN); }
                p.text(Pos2::new(r.left() + 34.0, r.center().y + 0.2), Align2::LEFT_CENTER, *label, fid(13.4, if selected { FONT_BOLD } else { FONT_SEMI }), if selected { TXT_ACTIVE } else { TXT_MUTED });
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() { new_sort = Some(*sort); }
                yy += 34.0;
            }
            yy += 8.0;
            p.line_segment([Pos2::new(left + 4.0, yy), Pos2::new(panel.right() - 12.0, yy)], Stroke::new(1.0_f32, Color32::from_rgb(109, 111, 116)));
            yy += 9.0;
            p.text(Pos2::new(left + 8.0, yy + 8.0), Align2::LEFT_CENTER, tr(lang, "FILTRAR", "FILTER"), fid(10.2, FONT_BOLD), Color32::from_rgb(164, 168, 176));
            yy += 22.0;
            let filters: [(&str, bool, u8); 2] = [
                (tr(lang, "Solo favoritos", "Favorites only"), app.sidebar_favorites_only, 0),
                (tr(lang, "Ocultar juegos no compatibles", "Hide incompatible games"), app.sidebar_hide_incompatible, 1),
            ];
            for (label, on, idx) in filters {
                let r = Rect::from_min_size(Pos2::new(left, yy), egui::vec2(row_w, 34.0));
                let resp = ui.interact(r, ui.id().with(("sidebar_filter_row", idx)), Sense::click());
                if on {
                    p.rect_filled(r, 8.0, Color32::from_white_alpha(20));
                } else if resp.hovered() {
                    p.rect_filled(r, 8.0, Color32::from_white_alpha(16));
                }
                let box_r = Rect::from_center_size(Pos2::new(r.left() + 18.0, r.center().y), egui::vec2(16.0, 16.0));
                p.rect_filled(box_r, 4.0, if on { FOCUS_CYAN } else { Color32::from_rgb(36, 39, 45) });
                p.rect_stroke(box_r, 4.0, Stroke::new(if on { 1.2_f32 } else { 1.4_f32 }, if on { FOCUS_CYAN } else { Color32::from_rgb(170, 174, 182) }), egui::StrokeKind::Inside);
                if on {
                    let c = box_r.center();
                    p.line_segment([Pos2::new(c.x - 3.6, c.y + 0.2), Pos2::new(c.x - 1.0, c.y + 3.0)], Stroke::new(1.9_f32, Color32::from_rgb(16, 24, 30)));
                    p.line_segment([Pos2::new(c.x - 1.0, c.y + 3.0), Pos2::new(c.x + 4.0, c.y - 3.0)], Stroke::new(1.9_f32, Color32::from_rgb(16, 24, 30)));
                }
                p.text(Pos2::new(r.left() + 34.0, r.center().y + 0.2), Align2::LEFT_CENTER, label, fid(13.2, FONT_SEMI), if on { TXT_ACTIVE } else { TXT_MUTED });
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    if idx == 0 { toggle_fav = true; } else { toggle_hide = true; }
                }
                yy += 34.0;
            }
        });
    if let Some(s) = new_sort { app.sidebar_sort = s; }
    if toggle_fav { app.sidebar_favorites_only = !app.sidebar_favorites_only; }
    if toggle_hide { app.sidebar_hide_incompatible = !app.sidebar_hide_incompatible; }
    if close { app.show_sidebar_sort_menu = false; }
}
