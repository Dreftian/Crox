use crox_core::i18n::tr;
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Margin, Pos2, Rect, RichText, Sense, Shape, Ui,
    Stroke, Vec2,
};

use crate::app::{CroxApp, Route};
use crate::ui::{accent_button, badge, col, fid, FONT_BOLD, FONT_SEMI};

const TOPBAR_BG: [u8; 3] = [28, 31, 37];
const TOPBAR_LINE: [u8; 3] = [105, 107, 111];
const WHITE: Color32 = Color32::from_rgb(248, 249, 251);

/// Native recreation of Wand's 56 px custom header, including drag region and window controls.
pub fn render(app: &mut CroxApp, ctx: &egui::Context) {
    let lang = app.lang();
    let game_mode = matches!(app.route, Route::Game(_));
    let profile = app.layout(ctx);
    let compact = profile.compact;
    let full_right = profile.full_right;
    let bar_fill = if game_mode {
        Color32::from_rgba_unmultiplied(22, 25, 30, 132)
    } else {
        col(TOPBAR_BG)
    };
    egui::TopBottomPanel::top("crox_topbar")
        .exact_height(56.0)
        .frame(egui::Frame::new().fill(bar_fill).inner_margin(Margin::same(0)))
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            let x0 = rect.left();
            let x1 = rect.right();
            let y0 = rect.top();
            let cy = y0 + 27.5;
            let painter = ui.painter().clone();
            painter.rect_filled(
                Rect::from_min_size(egui::pos2(x0, y0 + 55.0), egui::vec2(rect.width(), 1.0)),
                0.0,
                if game_mode { Color32::from_white_alpha(28) } else { col(TOPBAR_LINE) },
            );

            // Whole-bar drag region (later button hit-areas take precedence).
            let bg = ui.interact(rect, ui.id().with("topbar_drag_bg"), Sense::click_and_drag());
            if bg.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if bg.double_clicked() {
                toggle_maximized(ctx);
            }

            // CROX wordmark drawn in the same blocky geometric stencil lettering as Wand's logo.
            let logo_rect = Rect::from_min_size(egui::pos2(x0 + 6.0, y0 + 4.0), egui::vec2(124.0, 46.0));
            let logo = ui.interact(logo_rect, ui.id().with("topbar_logo"), Sense::click());
            if let Some(tex) = app.art.logo.as_ref() {
                let mark_rect = Rect::from_min_size(egui::pos2(x0 + 16.0, cy - 8.0), egui::vec2(80.0, 12.0));
                egui::Image::new(egui::load::SizedTexture::new(tex.id(), mark_rect.size()))
                    .fit_to_exact_size(mark_rect.size())
                    .paint_at(ui, mark_rect);
            }
            if logo.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                app.navigate(Route::Home);
            }

            // Back / forward. The smallest layout drops them so the logo, search, avatar and
            // window controls never collide.
            let narrow_compact = compact && rect.width() < 600.0;
            let back_active = app.history_idx > 0;
            let fwd_active = app.history_idx + 1 < app.history.len();
            let back_cx = if compact { x0 + 144.0 } else { x0 + 204.5 };
            if !narrow_compact {
                let back_rect = Rect::from_center_size(egui::pos2(back_cx, cy), egui::vec2(34.0, 40.0));
                let back = ui.interact(back_rect, ui.id().with("topbar_back"), Sense::click());
                // Wand keeps the back chevron bright even on the first screen; only forward dims.
                paint_arrow(&painter, back_rect.center(), true, Color32::WHITE);
                if back.on_hover_cursor(CursorIcon::PointingHand).clicked() && back_active {
                    app.go_back();
                }
                let fwd_rect = Rect::from_center_size(egui::pos2(back_cx + 32.0, cy), egui::vec2(34.0, 40.0));
                let fwd = ui.interact(fwd_rect, ui.id().with("topbar_forward"), Sense::click());
                let fwd_col = if fwd_active { Color32::WHITE } else { Color32::from_rgb(112, 116, 123) };
                paint_arrow(&painter, fwd_rect.center(), false, fwd_col);
                if fwd.on_hover_cursor(CursorIcon::PointingHand).clicked() && fwd_active {
                    app.go_forward();
                }
            }

            // Centered home pill + search pill. On narrow windows the search shrinks so it never
            // collides with the window controls; tapping it opens Wand's command-palette overlay.
            let avatar_cx = if full_right { x1 - 326.5 } else { x1 - 166.0 };
            let search_w = if compact {
                if narrow_compact {
                    (avatar_cx - 32.0 - (x0 + 100.0 + 47.0)).clamp(76.0, 250.0)
                } else {
                    (rect.width() - 620.0).clamp(132.0, 250.0)
                }
            } else { 280.0 };
            let group_w = 40.0 + 7.0 + search_w;
            let group_left = if compact {
                if narrow_compact { x0 + 100.0 } else { x0 + (rect.width() - group_w) * 0.5 }
            } else { x0 + (rect.width() - 327.0) * 0.5 + 1.5 };
            let home_center = egui::pos2(group_left + 20.0, cy);
            let home_rect = Rect::from_center_size(home_center, egui::vec2(40.0, 40.0));
            let home = ui.interact(home_rect, ui.id().with("topbar_home"), Sense::click());
            let home_t = ui.ctx().animate_bool_with_time(home.id.with("h"), home.hovered(), if app.motion_enabled() { 0.16 } else { 0.0 });
            let home_bg = col([(85.0 + 15.0 * home_t) as u8, (88.0 + 15.0 * home_t) as u8, (93.0 + 15.0 * home_t) as u8]);
            if home_t > 0.01 { painter.circle_stroke(home_center, 20.0 + 2.4 * home_t, Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(102, 255, 170, (130.0 * home_t) as u8))); }
            painter.circle_filled(home_center, 20.0 + 1.3 * home_t, home_bg);
            paint_home_icon(&painter, home_center);
            if home
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(tr(lang, "Inicio", "Home"))
                .clicked()
            {
                app.navigate(Route::Home);
            }

            let search_rect = Rect::from_min_size(egui::pos2(group_left + 47.0, y0 + 7.5), egui::vec2(search_w, 40.0));
            let search_hit = ui.interact(search_rect, ui.id().with("topbar_search_bg"), Sense::click());
            let search_t = ui.ctx().animate_bool_with_time(search_hit.id.with("h"), search_hit.hovered() || app.show_search_overlay, if app.motion_enabled() { 0.16 } else { 0.0 });
            let search_bg = col([(85.0 + 16.0 * search_t) as u8, (88.0 + 16.0 * search_t) as u8, (93.0 + 17.0 * search_t) as u8]);
            painter.rect_filled(search_rect, 20.0, search_bg);
            if search_t > 0.01 { painter.rect_stroke(search_rect, 20.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, (42.0 * search_t) as u8)), egui::StrokeKind::Inside); }
            paint_search_icon(&painter, egui::pos2(search_rect.left() + 19.0, cy));
            let search_label = if app.search_query.trim().is_empty() { tr(lang, "Buscar", "Search").to_string() } else { app.search_query.clone() };
            let label_galley = crate::ui::truncated_galley(&painter, &search_label, fid(14.0, FONT_SEMI), Color32::from_rgb(242, 243, 245), search_rect.width() - 54.0);
            painter.galley(egui::pos2(search_rect.left() + 39.0, cy - label_galley.size().y * 0.5), label_galley, Color32::from_rgb(242, 243, 245));
            if search_hit.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                app.show_search_overlay = !app.show_search_overlay;
                app.search_selected = 0;
                app.show_profile_menu = false;
            }

            // Right utilities, anchored to the right edge exactly as in Wand.
            if full_right {
            let help_center = egui::pos2(x1 - 446.5, cy);
            let help_rect = Rect::from_center_size(help_center, egui::vec2(40.0, 40.0));
            let help = ui.interact(help_rect, ui.id().with("topbar_help"), Sense::click());
            let help_t = ui.ctx().animate_bool_with_time(help.id.with("h"), help.hovered(), if app.motion_enabled() { 0.16 } else { 0.0 });
            painter.circle_filled(help_center, 16.0 + 1.4 * help_t, col([(72.0 + 12.0 * help_t) as u8, (75.0 + 13.0 * help_t) as u8, (81.0 + 14.0 * help_t) as u8]));
            painter.circle_stroke(help_center, 8.2, Stroke::new(1.8_f32, Color32::WHITE));
            painter.text(
                help_center + egui::vec2(0.0, 0.2),
                Align2::CENTER_CENTER,
                "?",
                fid(11.4, FONT_BOLD),
                Color32::WHITE,
            );
            painter.circle_filled(help_dot(help_center), 3.7, col([255, 255, 51]));
            if help
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(tr(lang, "Ayuda y arquitectura", "Help & architecture"))
                .clicked()
            {
                app.navigate(Route::Architecture);
            }

            let news_center = egui::pos2(x1 - 406.5, cy);
            let news_rect = Rect::from_center_size(news_center, egui::vec2(38.0, 40.0));
            let news = ui.interact(news_rect, ui.id().with("topbar_news"), Sense::click());
            let news_t = ui.ctx().animate_bool_with_time(news.id.with("h"), news.hovered(), if app.motion_enabled() { 0.16 } else { 0.0 });
            let news_col = Color32::from_rgb(255, 255, (51.0 + 75.0 * news_t) as u8);
            if news_t > 0.01 { painter.circle_filled(news_center, 15.0 + 1.6 * news_t, Color32::from_rgba_unmultiplied(255, 255, 80, (24.0 * news_t) as u8)); }
            paint_news_icon(&painter, news_center, news_col);
            if news
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(tr(lang, "Novedades", "What's new"))
                .clicked()
            {
                app.navigate(Route::Queue);
            }

            let clock_center = egui::pos2(x1 - 366.5, cy);
            let clock_rect = Rect::from_center_size(clock_center, egui::vec2(38.0, 40.0));
            let clock = ui.interact(clock_rect, ui.id().with("topbar_clock"), Sense::click());
            let clock_t = ui.ctx().animate_bool_with_time(clock.id.with("h"), clock.hovered(), if app.motion_enabled() { 0.16 } else { 0.0 });
            if clock_t > 0.01 { painter.circle_filled(clock_center, 14.0 + 1.8 * clock_t, Color32::from_white_alpha((26.0 * clock_t) as u8)); }
            paint_clock_icon(&painter, clock_center);
            if clock
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(tr(lang, "Mejores momentos", "Highlights"))
                .clicked()
            {
                app.navigate(Route::Clips);
            }

            // Asistencia Demo / Hazte Pro capsule.
            let pill_right = x1 - 159.0;
            let pill_rect = Rect::from_min_size(egui::pos2(pill_right - 144.0, y0 + 14.0), egui::vec2(144.0, 26.0));
            let pill = ui.interact(pill_rect, ui.id().with("topbar_pro"), Sense::click());
            let pill_t = ui.ctx().animate_bool_with_time(pill.id.with("h"), pill.hovered(), if app.motion_enabled() { 0.16 } else { 0.0 });
            if pill_t > 0.01 { painter.rect_filled(pill_rect.expand(1.5 + 3.0 * pill_t), 14.0, Color32::from_rgba_unmultiplied(125, 211, 252, (52.0 * pill_t) as u8)); }
            painter.rect_filled(pill_rect, 13.0, col([(206.0 + 20.0 * pill_t) as u8, (222.0 + 14.0 * pill_t) as u8, (246.0 + 6.0 * pill_t) as u8]));
            // Soft cyan gradient seam before the white CTA.
            let grad_left = pill_rect.left() + 40.0;
            let grad_right = pill_rect.left() + 72.0;
            for i in 0..12 {
                let t = i as f32 / 11.0;
                let xa = grad_left + (grad_right - grad_left) * (i as f32 / 12.0);
                let xb = grad_left + (grad_right - grad_left) * ((i + 1) as f32 / 12.0);
                let c = lerp_rgb([206, 222, 246], [210, 255, 255], t);
                painter.rect_filled(
                    Rect::from_min_max(egui::pos2(xa, pill_rect.top()), egui::pos2(xb + 0.5, pill_rect.bottom())),
                    0.0,
                    col(c),
                );
            }
            if pill_t > 0.01 {
                let glow = Rect::from_min_size(pill_rect.min, egui::vec2(66.0, 26.0));
                painter.rect_filled(glow, 13.0, Color32::from_white_alpha((18.0 * pill_t) as u8));
            }
            let white_left = pill_rect.left() + 65.0;
            painter.rect_filled(
                Rect::from_min_max(egui::pos2(white_left, pill_rect.top()), pill_rect.max),
                13.0,
                Color32::WHITE,
            );
            painter.text(
                egui::pos2(pill_rect.left() + 31.0, pill_rect.center().y - 4.0),
                Align2::CENTER_CENTER,
                if app.state.pro_demo_active { "PLAN" } else { "ASISTENCIA" },
                fid(6.8, FONT_BOLD),
                Color32::from_rgb(30, 39, 52),
            );
            painter.text(
                egui::pos2(pill_rect.left() + 31.0, pill_rect.center().y + 4.0),
                Align2::CENTER_CENTER,
                if app.state.pro_demo_active { "PRO" } else { "DE CROX" },
                fid(6.8, FONT_BOLD),
                Color32::from_rgb(30, 39, 52),
            );
            painter.text(
                egui::pos2((white_left + pill_rect.right()) * 0.5, pill_rect.center().y),
                Align2::CENTER_CENTER,
                if app.state.pro_demo_active { "PRO ACTIVO" } else { "HAZTE PRO" },
                fid(10.0, FONT_SEMI),
                Color32::from_rgb(14, 15, 17),
            );
            if pill
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text("Crox Pro")
                .clicked()
            {
                app.show_pro_modal = true;
            }

            // Separator.
            painter.line_segment(
                [egui::pos2(x1 - 144.0, y0 + 10.0), egui::pos2(x1 - 144.0, y0 + 47.0)],
                Stroke::new(1.0_f32, col([84, 87, 93])),
            );
            }

            // Avatar stays reachable on compact/medium windows; the rest of the cluster folds.
            let avatar_center = egui::pos2(avatar_cx, cy);
            let avatar_rect = Rect::from_center_size(avatar_center, egui::vec2(40.0, 40.0));
            let avatar = ui.interact(avatar_rect, ui.id().with("topbar_avatar"), Sense::click());
            paint_avatar(&painter, avatar_center, avatar.hovered());
            if avatar.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                app.show_profile_menu = !app.show_profile_menu;
                app.show_search_overlay = false;
            }

            // Custom window controls (minimize / maximize / close), 50 px apart.
            let min_cx = x1 - 119.0;
            let max_cx = x1 - 69.0;
            let close_cx = x1 - 19.0;
            let min_rect = Rect::from_center_size(egui::pos2(min_cx, cy), egui::vec2(46.0, 34.0));
            let min_resp = ui.interact(min_rect, ui.id().with("win_min"), Sense::click());
            let min_t = ui.ctx().animate_bool_with_time(min_resp.id.with("h"), min_resp.hovered(), if app.motion_enabled() { 0.12 } else { 0.0 });
            if min_t > 0.01 { painter.rect_filled(min_rect, 6.0, Color32::from_rgba_unmultiplied(64, 69, 79, (255.0 * min_t) as u8)); }
            painter.line_segment(
                [egui::pos2(min_cx - 5.5, cy), egui::pos2(min_cx + 5.5, cy)],
                Stroke::new(1.6_f32, WHITE),
            );
            if min_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }

            let max_rect = Rect::from_center_size(egui::pos2(max_cx, cy), egui::vec2(46.0, 34.0));
            let max_resp = ui.interact(max_rect, ui.id().with("win_max"), Sense::click());
            let max_t = ui.ctx().animate_bool_with_time(max_resp.id.with("h"), max_resp.hovered(), if app.motion_enabled() { 0.12 } else { 0.0 });
            if max_t > 0.01 { painter.rect_filled(max_rect, 6.0, Color32::from_rgba_unmultiplied(64, 69, 79, (255.0 * max_t) as u8)); }
            painter.rect_stroke(
                Rect::from_center_size(egui::pos2(max_cx, cy), egui::vec2(10.0, 10.0)),
                0.0,
                Stroke::new(1.6_f32, WHITE),
                egui::StrokeKind::Inside,
            );
            if max_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                toggle_maximized(ctx);
            }

            let close_rect = Rect::from_center_size(egui::pos2(close_cx, cy), egui::vec2(46.0, 34.0));
            let close_resp = ui.interact(close_rect, ui.id().with("win_close"), Sense::click());
            let close_t = ui.ctx().animate_bool_with_time(close_resp.id.with("h"), close_resp.hovered(), if app.motion_enabled() { 0.12 } else { 0.0 });
            if close_t > 0.01 { painter.rect_filled(close_rect, 6.0, Color32::from_rgba_unmultiplied(196, 43, 28, (255.0 * close_t) as u8)); }
            let x_off = 5.0;
            let close_col = if close_resp.hovered() { Color32::WHITE } else { col([240, 242, 245]) };
            painter.line_segment([egui::pos2(close_cx - x_off, cy - x_off), egui::pos2(close_cx + x_off, cy + x_off)], Stroke::new(1.6_f32, close_col));
            painter.line_segment([egui::pos2(close_cx + x_off, cy - x_off), egui::pos2(close_cx - x_off, cy + x_off)], Stroke::new(1.6_f32, close_col));
            if close_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    render_search_overlay(app, ctx);
}

fn help_dot(center: Pos2) -> Pos2 {
    egui::pos2(center.x + 13.0, center.y - 13.0)
}

fn search_section(ui: &mut Ui, label: &str) {
    ui.add_space(8.0);
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), Sense::hover());
    ui.painter().text(
        egui::pos2(r.left() + 8.0, r.bottom() - 4.0),
        Align2::LEFT_BOTTOM,
        label,
        fid(11.8, FONT_BOLD),
        WHITE,
    );
}

fn search_row(
    ui: &mut Ui,
    app: &CroxApp,
    gi: usize,
    idx: usize,
    selected: &mut usize,
    chosen: &mut Option<String>,
) {
    let Some(game) = app.state.games.get(gi) else { return };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 43.0), Sense::click());
    if resp.hovered() {
        *selected = idx;
    }
    let active = *selected == idx;
    let p = ui.painter().clone();
    if active {
        p.rect_filled(Rect::from_min_size(rect.min + egui::vec2(4.0, 1.5), egui::vec2(rect.width() - 8.0, rect.height() - 3.0)), 8.0, Color32::from_white_alpha(24));
    }
    let icon_rect = Rect::from_min_size(egui::pos2(rect.left() + 10.0, rect.center().y - 14.0), egui::vec2(28.0, 28.0));
    let tex = game.steam_app_id.and_then(|id| app.art.icon(id).or_else(|| app.art.row(id)));
    if let Some(tid) = tex {
        egui::Image::new(egui::load::SizedTexture::new(tid, icon_rect.size()))
            .fit_to_exact_size(icon_rect.size())
            .corner_radius(CornerRadius::same(5))
            .paint_at(ui, icon_rect);
    } else {
        p.rect_filled(icon_rect, 5.0, col(game.accent_rgb));
        let initial = game.title.chars().next().unwrap_or('C').to_string();
        p.text(icon_rect.center(), Align2::CENTER_CENTER, initial, fid(12.0, FONT_BOLD), Color32::WHITE);
    }
    let title = crate::ui::truncated_galley(&p, &game.title, fid(16.0, FONT_BOLD), WHITE, rect.width() - 112.0);
    p.galley(egui::pos2(rect.left() + 50.0, rect.center().y - title.size().y * 0.5), title, WHITE);
    if active {
        p.text(egui::pos2(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, "↵", fid(13.0, FONT_SEMI), Color32::from_rgb(170, 174, 182));
    }
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        *chosen = Some(game.id.clone());
    }
}

/// Wand's search command palette: opens from the top search pill, shows recent games and the
/// installed library, supports keyboard navigation (↑/↓/Enter/Esc) and live filtering.
fn render_search_overlay(app: &mut CroxApp, ctx: &egui::Context) {
    if !app.show_search_overlay {
        return;
    }
    let screen = ctx.screen_rect();
    let layout = app.layout(ctx);
    let lang = app.lang();
    let q = app.search_query.trim().to_lowercase();
    let recent_indices: Vec<usize> = if q.is_empty() {
        let mut ids: Vec<String> = Vec::new();
        for s in &app.state.sessions {
            if !ids.contains(&s.game_id) { ids.push(s.game_id.clone()); }
            if ids.len() >= 2 { break; }
        }
        ids.iter().filter_map(|id| app.state.games.iter().position(|g| &g.id == id)).collect()
    } else {
        Vec::new()
    };
    let game_indices: Vec<usize> = app
        .state
        .games
        .iter()
        .enumerate()
        .filter(|(_, g)| q.is_empty() || g.title.to_lowercase().contains(&q) || g.platform.to_lowercase().contains(&q) || g.genre.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect();
    let mut ordered: Vec<usize> = recent_indices.clone();
    ordered.extend(game_indices.iter().copied());
    let total = ordered.len();
    let mut selected = if total == 0 { 0 } else { app.search_selected.min(total - 1) };

    let (up, down, enter) = ctx.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown), i.key_pressed(egui::Key::Enter)));
    if total > 0 {
        if down { selected = (selected + 1) % total; }
        if up { selected = (selected + total - 1) % total; }
    }
    let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let mut close = esc;
    let mut chosen: Option<String> = None;

    // Clicking anywhere outside dismisses the palette, like Wand.
    egui::Area::new(egui::Id::new("crox_search_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::ZERO)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::click());
            if resp.clicked() { close = true; }
        });

    let width = (screen.width() - 32.0).clamp(318.0, 630.0);
    let left = screen.left() + (screen.width() - width) * 0.5;
    let slide_t = ctx.animate_bool_with_time(egui::Id::new("crox_search_slide"), true, if app.motion_enabled() { 0.14 } else { 0.0 });
    let top = 64.0 - (1.0 - slide_t) * 8.0;
    let max_list_h = (screen.height() - 64.0 - 168.0).clamp(140.0, 430.0);

    egui::Area::new(egui::Id::new("crox_search_overlay"))
        .order(egui::Order::Tooltip)
        .fixed_pos(egui::pos2(left, top))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(27, 30, 35))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(58, 62, 69)))
                .corner_radius(CornerRadius::same(16))
                .inner_margin(Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.set_width(width - 32.0);
                    let (row_rect, _) = ui.allocate_exact_size(egui::vec2(width - 32.0, 42.0), Sense::hover());
                    let p = ui.painter().clone();
                    paint_search_icon(&p, egui::pos2(row_rect.left() + 14.0, row_rect.center().y - 1.0));
                    let hint_w = if layout.compact { 0.0 } else { 164.0 };
                    let edit_rect = Rect::from_min_max(
                        egui::pos2(row_rect.left() + 38.0, row_rect.top() + 1.0),
                        egui::pos2(row_rect.right() - hint_w, row_rect.bottom() - 1.0),
                    );
                    let search_changed;
                    {
                        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
                        child.visuals_mut().override_text_color = Some(WHITE);
                        let resp = child.add(
                            egui::TextEdit::singleline(&mut app.search_query)
                                .id(egui::Id::new("crox_search_palette_edit"))
                                .frame(false)
                                .hint_text(RichText::new(tr(lang, "Buscar", "Search")).size(19.0).strong().color(Color32::from_rgb(220, 223, 228)))
                                .font(fid(19.0, FONT_BOLD))
                                .text_color(WHITE)
                                .margin(Margin::symmetric(0, 0))
                                .desired_width(edit_rect.width()),
                        );
                        resp.request_focus();
                        search_changed = resp.changed();
                    }
                    if search_changed { selected = 0; }
                    if !layout.compact {
                        p.text(egui::pos2(row_rect.right() - 4.0, row_rect.center().y), Align2::RIGHT_CENTER, "Usa ↑ ↓ para navegar", fid(11.2, FONT_SEMI), Color32::from_rgb(205, 208, 214));
                    }
                    ui.add_space(4.0);
                    let sep = ui.available_width();
                    let (sep_rect, _) = ui.allocate_exact_size(egui::vec2(sep, 1.0), Sense::hover());
                    ui.painter().rect_filled(sep_rect, 0.0, Color32::from_rgb(55, 59, 66));
                    ui.add_space(2.0);
                    egui::ScrollArea::vertical()
                        .id_salt("crox_search_results_scroll")
                        .max_height(max_list_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(0.0, 1.0);
                            let mut idx = 0usize;
                            if !recent_indices.is_empty() {
                                search_section(ui, tr(lang, "Partidas recientes", "Recent sessions"));
                                for gi in &recent_indices {
                                    search_row(ui, app, *gi, idx, &mut selected, &mut chosen);
                                    idx += 1;
                                }
                            }
                            if !game_indices.is_empty() {
                                search_section(ui, tr(lang, "Mis juegos", "My games"));
                                for gi in &game_indices {
                                    search_row(ui, app, *gi, idx, &mut selected, &mut chosen);
                                    idx += 1;
                                }
                            } else if !q.is_empty() {
                                search_section(ui, tr(lang, "Sin resultados", "No results"));
                                let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), Sense::hover());
                                ui.painter().text(egui::pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, format!("No hay juegos instalados que coincidan con «{}».", app.search_query.trim()), fid(12.5, FONT_SEMI), Color32::from_rgb(164, 168, 176));
                            }
                            ui.add_space(4.0);
                        });
                });
        });

    app.search_selected = if total == 0 { 0 } else { selected.min(total - 1) };
    if enter && chosen.is_none() && total > 0 {
        if let Some(gi) = ordered.get(app.search_selected) {
            chosen = app.state.games.get(*gi).map(|g| g.id.clone());
        }
    }
    if chosen.is_some() || close {
        app.show_search_overlay = false;
        app.search_query.clear();
        app.search_selected = 0;
    }
    if let Some(id) = chosen {
        app.navigate(Route::Game(id));
    }
}

fn toggle_maximized(ctx: &egui::Context) {
    let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
}

fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

fn paint_arrow(painter: &egui::Painter, c: Pos2, left: bool, color: Color32) {
    let d = if left { -1.0_f32 } else { 1.0_f32 };
    let stroke = Stroke::new(2.0_f32, color);
    painter.line_segment([egui::pos2(c.x - 6.0 * d, c.y), egui::pos2(c.x + 6.0 * d, c.y)], stroke);
    painter.add(Shape::line(
        vec![egui::pos2(c.x + 0.5 * d, c.y - 5.0), egui::pos2(c.x + 6.5 * d, c.y), egui::pos2(c.x + 0.5 * d, c.y + 5.0)],
        stroke,
    ));
}

fn paint_home_icon(painter: &egui::Painter, c: Pos2) {
    let stroke = Stroke::new(2.05_f32, Color32::WHITE);
    painter.add(Shape::line(
        vec![egui::pos2(c.x - 7.5, c.y - 0.5), egui::pos2(c.x, c.y - 7.5), egui::pos2(c.x + 7.5, c.y - 0.5)],
        stroke,
    ));
    painter.add(Shape::line(
        vec![egui::pos2(c.x - 5.2, c.y - 2.0), egui::pos2(c.x - 5.2, c.y + 6.2), egui::pos2(c.x + 5.2, c.y + 6.2), egui::pos2(c.x + 5.2, c.y - 2.0)],
        stroke,
    ));
}

fn paint_search_icon(painter: &egui::Painter, c: Pos2) {
    painter.circle_stroke(egui::pos2(c.x - 1.0, c.y - 1.0), 5.0, Stroke::new(2.2_f32, Color32::WHITE));
    painter.line_segment(
        [egui::pos2(c.x + 2.8, c.y + 2.8), egui::pos2(c.x + 6.8, c.y + 6.8)],
        Stroke::new(2.4_f32, Color32::WHITE),
    );
}

fn paint_news_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let outer = Rect::from_center_size(c + egui::vec2(-1.5, 0.0), egui::vec2(16.0, 15.0));
    painter.rect_stroke(outer, 2.0, Stroke::new(2.0_f32, color), egui::StrokeKind::Inside);
    painter.rect_filled(
        Rect::from_min_size(c + egui::vec2(1.5, 1.5), egui::vec2(5.4, 5.4)),
        1.0,
        color,
    );
    painter.line_segment(
        [c + egui::vec2(-6.0, -4.0), c + egui::vec2(-2.0, -4.0)],
        Stroke::new(1.7_f32, color),
    );
}

fn paint_clock_icon(painter: &egui::Painter, c: Pos2) {
    let stroke = Stroke::new(1.8_f32, Color32::WHITE);
    painter.circle_stroke(c, 7.0, stroke);
    painter.line_segment([c + egui::vec2(-5.0, -5.0), c + egui::vec2(-8.2, -8.2)], stroke);
    painter.line_segment([c + egui::vec2(5.0, -5.0), c + egui::vec2(8.2, -8.2)], stroke);
    painter.line_segment([c, c + egui::vec2(0.0, -4.3)], Stroke::new(1.7_f32, Color32::WHITE));
    painter.line_segment([c, c + egui::vec2(3.2, 1.8)], Stroke::new(1.7_f32, Color32::WHITE));
}

fn paint_avatar(painter: &egui::Painter, c: Pos2, hovered: bool) {
    painter.circle_filled(c, 16.0, if hovered { col([92, 96, 103]) } else { col([76, 80, 87]) });
    painter.circle_filled(c, 13.2, col([42, 46, 52]));
    painter.circle_filled(c, 11.2, col([31, 35, 41]));
    // Abstract dark avatar face, close to the original account emblem.
    let dark = col([12, 14, 17]);
    painter.circle_filled(c + egui::vec2(-3.8, -1.8), 1.25, dark);
    painter.circle_filled(c + egui::vec2(3.8, -1.8), 1.25, dark);
    painter.add(Shape::line(
        vec![c + egui::vec2(-4.2, 3.0), c + egui::vec2(0.0, 4.6), c + egui::vec2(4.2, 3.0)],
        Stroke::new(1.3_f32, dark),
    ));
    painter.circle_stroke(c, 14.6, Stroke::new(1.6_f32, col([112, 116, 123])));
}

pub fn render_modals(app: &mut CroxApp, ctx: &egui::Context) {
    let p = app.palette();
    let lang = app.lang();

    if app.show_pro_modal {
        crate::ui::pro::render(app, ctx);
    }

    if let Some(app_id) = app.store_appid {
        let mut open = true;
        let mut close_clicked = false;
        let title = crate::ui::home::title_for_appid(app_id);
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(430.0)
            .show(ctx, |ui| {
                if let Some(tid) = app.art.row(app_id) {
                    ui.add(
                        egui::Image::new(egui::load::SizedTexture::new(tid, egui::vec2(396.0, 188.0)))
                            .fit_to_exact_size(egui::vec2(396.0, 188.0))
                            .corner_radius(CornerRadius::same(10)),
                    );
                }
                ui.add_space(10.0);
                ui.label(
                    RichText::new(tr(lang, "Juego destacado en Steam · todavía no está en tu biblioteca local.", "Featured on Steam · not in your local library yet."))
                        .color(col(p.text_muted))
                        .size(12.4),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if accent_button(ui, &p, tr(lang, "Ver en Steam", "View on Steam"), Vec2::new(140.0, 32.0)) {
                        ctx.open_url(egui::OpenUrl::new_tab(format!("https://store.steampowered.com/app/{app_id}/")));
                    }
                    if ui.button(tr(lang, "Cerrar", "Close")).clicked() {
                        close_clicked = true;
                    }
                });
            });
        if !open || close_clicked {
            app.store_appid = None;
        }
    }

    if app.show_remote_modal {
        let mut open = app.show_remote_modal;
        let mut toggle_srv: Option<bool> = None;
        egui::Window::new(tr(lang, "Crox Remote — Control LAN real", "Crox Remote — Live LAN Control"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(380.0)
            .show(ctx, |ui| {
                ui.label(RichText::new(tr(lang, "Abre la dirección en tu móvil (mismo Wi-Fi) y usa el PIN para activar/desactivar mods en tiempo real.", "Open this URL on your phone (same Wi-Fi) and use the PIN to toggle mods live.")).color(col(p.text_muted)).size(12.2));
                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(col(p.canvas))
                    .stroke(Stroke::new(1.0_f32, col(p.accent)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new(tr(lang, "PIN DE EMPAREJAMIENTO", "PAIRING PIN")).color(col(p.text_muted)).size(10.5));
                            ui.label(RichText::new(&app.state.settings.remote_pin).color(col(p.accent)).size(32.0).strong());
                            ui.label(RichText::new(format!("http://{}:{}", app.lan_ip, app.state.settings.remote_port)).color(col(p.cyan)).size(13.0));
                        });
                    });
                ui.add_space(10.0);
                let active = app.remote_server.is_some();
                ui.horizontal(|ui| {
                    if active {
                        badge(ui, "SERVIDOR ACTIVO", col(p.success), col(p.accent_text));
                        if ui.button(tr(lang, "Detener servidor", "Stop server")).clicked() {
                            toggle_srv = Some(false);
                        }
                    } else if accent_button(ui, &p, tr(lang, "Iniciar servidor LAN", "Start LAN server"), Vec2::new(170.0, 32.0)) {
                        toggle_srv = Some(true);
                    }
                    if ui.button(tr(lang, "Nuevo PIN", "New PIN")).clicked() {
                        let v = (chrono::Local::now().timestamp_millis().abs() % 900_000) + 100_000;
                        app.state.settings.remote_pin = format!("{}-{:03}", v / 1000, v % 1000);
                        app.mark_dirty();
                    }
                });
            });
        app.show_remote_modal = open;
        if let Some(go) = toggle_srv {
            if go { app.start_remote_server(); } else { app.stop_remote_server(); }
        }
    }

    if app.show_add_game_modal {
        let mut open = app.show_add_game_modal;
        let mut submit = false;
        egui::Window::new(tr(lang, "Añadir juego personalizado (.exe)", "Add custom game (.exe)"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(430.0)
            .show(ctx, |ui| {
                ui.label(tr(lang, "Nombre:", "Title:"));
                ui.add(egui::TextEdit::singleline(&mut app.new_game_title).desired_width(f32::INFINITY));
                ui.add_space(6.0);
                ui.label(tr(lang, "Ejecutable (ej. MiJuego.exe):", "Process executable (e.g. MyGame.exe):"));
                ui.add(egui::TextEdit::singleline(&mut app.new_game_exe).desired_width(f32::INFINITY));
                ui.add_space(6.0);
                ui.label(tr(lang, "Ruta completa al .exe (opcional):", "Full path to .exe (optional):"));
                ui.add(egui::TextEdit::singleline(&mut app.new_game_path).desired_width(f32::INFINITY));
                ui.add_space(12.0);
                if accent_button(ui, &p, tr(lang, "Añadir a biblioteca", "Add to library"), Vec2::new(180.0, 32.0)) {
                    submit = true;
                }
            });
        app.show_add_game_modal = open;
        if submit { app.add_custom_game(); }
    }

    if app.show_add_mod_modal {
        let mut open = app.show_add_mod_modal;
        let mut submit = false;
        egui::Window::new(tr(lang, "Nuevo mod / control personalizado", "New custom mod / control"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(400.0)
            .show(ctx, |ui| {
                ui.label(tr(lang, "Nombre del control:", "Control name:"));
                ui.add(egui::TextEdit::singleline(&mut app.new_mod_name).desired_width(f32::INFINITY));
                ui.add_space(6.0);
                ui.label(tr(lang, "Atajo (ej. F6, F7, Num 3):", "Hotkey (e.g. F6, F7, Num 3):"));
                ui.add(egui::TextEdit::singleline(&mut app.new_mod_hotkey).desired_width(f32::INFINITY));
                ui.add_space(6.0);
                ui.checkbox(&mut app.new_mod_is_numeric, tr(lang, "Tipo deslizador numérico (Slider)", "Numeric slider type"));
                ui.add_space(6.0);
                ui.label(tr(lang, "Categoría:", "Category:"));
                ui.horizontal_wrapped(|ui| {
                    for c in crox_core::model::ModCategory::ALL {
                        if ui.selectable_label(app.new_mod_cat == c, c.label(lang)).clicked() {
                            app.new_mod_cat = c;
                        }
                    }
                });
                ui.add_space(10.0);
                if accent_button(ui, &p, tr(lang, "Guardar mod", "Save mod"), Vec2::new(140.0, 30.0)) {
                    submit = true;
                }
            });
        app.show_add_mod_modal = open;
        if submit {
            if let Route::Game(gid) = app.route.clone() {
                app.add_custom_mod(&gid);
            }
        }
    }

    render_profile_menu(app, ctx);
    crate::ui::lua_console::render(app, ctx);
    crate::ui::settings::render_overlay(app, ctx);
}

#[derive(Clone, Copy)]
enum ProfileAction {
    Profile,
    Help,
    Steam,
    Discord,
    Rewards,
    Feedback,
    Lua,
    Settings,
}

fn render_profile_menu(app: &mut CroxApp, ctx: &egui::Context) {
    if !app.show_profile_menu {
        return;
    }
    let lang = app.lang();
    let motion = app.motion_enabled();
    let open_t = ctx.animate_bool_with_time(egui::Id::new("crox_profile_menu_open"), true, if motion { 0.16 } else { 0.0 });
    if open_t < 1.0 { ctx.request_repaint(); }
    let slide = (1.0 - open_t) * 10.0;
    let ink = Color32::from_white_alpha((255.0 * open_t) as u8);
    let menu_ctx = ctx.clone();
    let screen = ctx.screen_rect();
    let mut action: Option<ProfileAction> = None;
    let mut close = false;

    egui::Area::new(egui::Id::new("crox_profile_menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::ZERO)
        .show(ctx, |ui| {
            let (backdrop, back_resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let p = ui.painter().clone();
            let _ = backdrop;
            if back_resp.clicked() {
                close = true;
            }
            let width = 290.0;
            let height = 392.0;
            let rect = Rect::from_min_size(
                Pos2::new(screen.right() - 42.0 - width, 60.0 + slide),
                Vec2::new(width, height),
            );
            p.rect_filled(rect.translate(Vec2::new(0.0, 8.0)), 16.0, Color32::from_black_alpha((70.0 * open_t) as u8));
            p.rect_filled(rect, 16.0, Color32::from_rgba_unmultiplied(64, 68, 75, (245.0 * open_t) as u8));
            p.rect_stroke(rect, 16.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(103, 108, 118, (255.0 * open_t) as u8)), egui::StrokeKind::Inside);

            let inner_l = rect.left() + 8.0;
            let inner_r = rect.right() - 8.0;
            let text_x = rect.left() + 56.0;
            let mut y = rect.top() + 4.0;

            let draw_row = |ui: &mut Ui, y: f32, h: f32, id: &str, label: &str, kind: &str, ext: bool, accent: bool, action_value: ProfileAction, action_out: &mut Option<ProfileAction>| {
                let r = Rect::from_min_size(Pos2::new(inner_l, y), Vec2::new(inner_r - inner_l, h));
                let resp = ui.interact(r, ui.id().with(("crox_profile_item", id)), Sense::click());
                let painter = ui.painter().clone();
                let hv = menu_ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), if motion { 0.14 } else { 0.0 });
                if hv > 0.01 {
                    painter.rect_filled(r, 8.0, Color32::from_white_alpha((15.0 * hv) as u8));
                }
                let cy = r.center().y;
                if kind == "profile" {
                    paint_avatar(&painter, Pos2::new(rect.left() + 30.0, cy), false);
                } else {
                    paint_profile_icon(&painter, Pos2::new(rect.left() + 30.0, cy), kind, ink);
                }
                painter.text(Pos2::new(text_x, cy), Align2::LEFT_CENTER, label, fid(15.0, if accent { FONT_BOLD } else { FONT_SEMI }), ink);
                if ext {
                    let c = Pos2::new(r.right() - 18.0, cy);
                    painter.line_segment([c + Vec2::new(-4.0, 4.0), c + Vec2::new(4.0, -4.0)], Stroke::new(1.5_f32, ink));
                    painter.line_segment([c + Vec2::new(-2.0, -4.0), c + Vec2::new(4.0, -4.0)], Stroke::new(1.5_f32, ink));
                    painter.line_segment([c + Vec2::new(4.0, -4.0), c + Vec2::new(4.0, 2.0)], Stroke::new(1.5_f32, ink));
                }
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    *action_out = Some(action_value);
                }
            };

            draw_row(ui, y, 44.0, "profile", tr(lang, "Mi perfil", "My profile"), "profile", false, false, ProfileAction::Profile, &mut action);
            y += 44.0;
            p.line_segment([Pos2::new(inner_l + 6.0, y + 6.0), Pos2::new(inner_r - 6.0, y + 6.0)], Stroke::new(1.0_f32, col([100, 105, 114])));
            y += 16.0;
            draw_row(ui, y, 38.0, "help", tr(lang, "Ayuda", "Help"), "help", true, false, ProfileAction::Help, &mut action);
            y += 40.0;
            draw_row(ui, y, 38.0, "lua", tr(lang, "Scripts Lua", "Lua scripts"), "chat", false, false, ProfileAction::Lua, &mut action);
            y += 40.0;
            draw_row(ui, y, 38.0, "steam", tr(lang, "Conectar a Steam", "Connect to Steam"), "steam", false, false, ProfileAction::Steam, &mut action);
            y += 40.0;
            draw_row(ui, y, 38.0, "discord", "Discord", "discord", true, false, ProfileAction::Discord, &mut action);
            y += 40.0;
            draw_row(ui, y, 38.0, "rewards", tr(lang, "Recompensas", "Rewards"), "gift", false, false, ProfileAction::Rewards, &mut action);
            y += 40.0;
            draw_row(ui, y, 38.0, "feedback", tr(lang, "Compartir comentarios", "Share feedback"), "chat", false, false, ProfileAction::Feedback, &mut action);
            y += 38.0;
            p.line_segment([Pos2::new(inner_l + 6.0, y + 10.0), Pos2::new(inner_r - 6.0, y + 10.0)], Stroke::new(1.0_f32, col([100, 105, 114])));
            y += 20.0;
            draw_row(ui, y, 40.0, "settings", tr(lang, "Configuración", "Settings"), "gear", false, false, ProfileAction::Settings, &mut action);
        });

    if let Some(act) = action {
        close = true;
        match act {
            ProfileAction::Profile => {
                app.settings_section = crate::app::SettingsSection::Account;
                app.show_settings_overlay = true;
            }
            ProfileAction::Help => {
                app.navigate(Route::Architecture);
            }
            ProfileAction::Steam => {
                app.rescan_steam();
            }
            ProfileAction::Discord => {
                ctx.open_url(egui::OpenUrl::new_tab("https://discord.com/"));
            }
            ProfileAction::Rewards => {
                app.show_pro_modal = true;
            }
            ProfileAction::Lua => {
                app.show_lua_console = true;
            }
            ProfileAction::Feedback => {
                let text = format!("Crox {} · Comentarios: ", env!("CARGO_PKG_VERSION"));
                ctx.copy_text(text);
                app.notify(tr(lang, "Plantilla de comentarios copiada al portapapeles.", "Feedback template copied to the clipboard."), false);
            }
            ProfileAction::Settings => {
                app.settings_section = crate::app::SettingsSection::General;
                app.show_settings_overlay = true;
            }
        }
    }
    if close {
        app.show_profile_menu = false;
    }
}

fn paint_profile_icon(painter: &egui::Painter, c: Pos2, kind: &str, color: Color32) {
    let s = Stroke::new(1.7_f32, color);
    match kind {
        "help" => {
            painter.circle_stroke(c, 8.0, s);
            painter.text(c + Vec2::new(0.0, 0.5), Align2::CENTER_CENTER, "?", fid(12.0, FONT_BOLD), color);
        }
        "steam" => {
            painter.circle_stroke(c, 8.0, s);
            painter.circle_filled(c + Vec2::new(-2.5, 2.2), 1.8, color);
            painter.circle_filled(c + Vec2::new(3.2, -2.2), 1.8, color);
            painter.line_segment([c + Vec2::new(-2.0, 1.8), c + Vec2::new(3.0, -1.8)], Stroke::new(1.6_f32, color));
        }
        "discord" => {
            let r = Rect::from_center_size(c, Vec2::new(17.0, 12.0));
            painter.rect_filled(r, 5.0, color);
            painter.rect_filled(Rect::from_min_size(Pos2::new(c.x - 7.0, c.y + 4.0), Vec2::new(4.0, 4.0)), 0.0, color);
            painter.circle_filled(c + Vec2::new(-3.6, -0.5), 1.8, col([64, 68, 75]));
            painter.circle_filled(c + Vec2::new(3.6, -0.5), 1.8, col([64, 68, 75]));
        }
        "gift" => {
            let body = Rect::from_center_size(c + Vec2::new(0.0, 2.0), Vec2::new(13.0, 9.0));
            painter.rect_stroke(body, 1.8, s, egui::StrokeKind::Inside);
            painter.line_segment([c + Vec2::new(-8.0, -3.0), c + Vec2::new(8.0, -3.0)], s);
            painter.line_segment([c + Vec2::new(0.0, -3.0), c + Vec2::new(0.0, 6.5)], s);
            painter.circle_stroke(c + Vec2::new(-2.7, -5.2), 2.4, s);
            painter.circle_stroke(c + Vec2::new(2.7, -5.2), 2.4, s);
        }
        "chat" => {
            let r = Rect::from_center_size(c + Vec2::new(0.0, -1.0), Vec2::new(15.0, 11.0));
            painter.rect_stroke(r, 3.0, s, egui::StrokeKind::Inside);
            painter.line_segment([c + Vec2::new(-4.0, 4.5), c + Vec2::new(-5.0, 7.5)], s);
            painter.line_segment([c + Vec2::new(-5.0, 7.5), c + Vec2::new(-1.0, 4.5)], s);
        }
        "gear" => {
            painter.circle_stroke(c, 4.2, s);
            painter.circle_stroke(c, 7.2, Stroke::new(2.0_f32, color));
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let d = Vec2::new(a.cos(), a.sin());
                painter.line_segment([c + d * 6.3, c + d * 9.0], Stroke::new(2.0_f32, color));
            }
            painter.circle_filled(c, 2.3, col([64, 68, 75]));
        }
        _ => {}
    }
}
