use crox_core::i18n::tr;
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Margin, Painter, Pos2, Rect, RichText, Sense, Shape, Ui,
    Stroke, Vec2,
};

use crate::app::{CroxApp, Route};
use crate::ui::{accent_button, badge, col, fid, FONT_BOLD, FONT_SEMI};

const TOPBAR_BG: [u8; 3] = [28, 31, 36];
const TOPBAR_PULSE_BG: [u8; 3] = [22, 25, 29];
const TOPBAR_LINE: [u8; 3] = [105, 107, 111];
const TOPBAR_PULSE_LINE: [u8; 3] = [38, 41, 48];
const PROFILE_MENU_BG: Color32 = Color32::from_rgb(38, 41, 47);
const WHITE: Color32 = Color32::from_rgb(248, 249, 251);
const ARROW_DIM: Color32 = Color32::from_rgb(112, 116, 123);
const TOPBAR_H: f32 = 59.0;

/// Native recreation of Wand's 56 px custom header, including drag region and window controls.
pub fn render(app: &mut CroxApp, ctx: &egui::Context) {
    let lang = app.lang();
    let game_mode = matches!(app.route, Route::Game(_));
    let pulse_mode = matches!(app.route, Route::Queue);
    let profile = app.layout(ctx);
    let compact = profile.compact;
    let full_right = profile.full_right;
    let bar_fill = if game_mode {
        Color32::from_rgba_unmultiplied(22, 25, 30, 132)
    } else if pulse_mode {
        col(TOPBAR_PULSE_BG)
    } else {
        col(TOPBAR_BG)
    };
    let bar_line = if game_mode {
        Color32::from_white_alpha(28)
    } else if pulse_mode {
        col(TOPBAR_PULSE_LINE)
    } else {
        col(TOPBAR_LINE)
    };
    // Reserve the 59 px header strip in layout while keeping its fill transparent so the
    // Order::Middle overlay below paints once (no double-blending in game mode) and stays
    // strictly above scrolled CentralPanel content on non-game routes.
    let mut top_rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(ctx.screen_rect().width(), TOPBAR_H));
    egui::TopBottomPanel::top("crox_topbar")
        .exact_height(TOPBAR_H)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin::same(0)))
        .show(ctx, |ui| {
            top_rect = ui.max_rect();
        });

    egui::Area::new(egui::Id::new("crox_topbar_overlay"))
        .order(egui::Order::Middle)
        .fixed_pos(top_rect.min)
        .constrain(false)
        .movable(false)
        .fade_in(false)
        .interactable(true)
        .show(ctx, |ui| {
            let rect = Rect::from_min_size(top_rect.min, top_rect.size());
            ui.expand_to_include_rect(rect);
            ui.set_clip_rect(rect);
            let x0 = rect.left();
            let x1 = rect.right();
            let y0 = rect.top();
            let cy = y0 + 29.0;
            let painter = ui.painter().clone();
            painter.rect_filled(rect, 0.0, bar_fill);
            painter.rect_filled(
                Rect::from_min_size(egui::pos2(x0, y0 + TOPBAR_H - 1.0), egui::vec2(rect.width(), 1.0)),
                0.0,
                bar_line,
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
                // Both chevrons dim when there is no history in that direction (Wand home).
                let back_col = if back_active { Color32::WHITE } else { ARROW_DIM };
                paint_arrow(&painter, back_rect.center(), true, back_col);
                if back.on_hover_cursor(CursorIcon::PointingHand).clicked() && back_active {
                    app.go_back();
                }
                let fwd_rect = Rect::from_center_size(egui::pos2(back_cx + 32.0, cy), egui::vec2(34.0, 40.0));
                let fwd = ui.interact(fwd_rect, ui.id().with("topbar_forward"), Sense::click());
                let fwd_col = if fwd_active { Color32::WHITE } else { ARROW_DIM };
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
            // Píldora #484C53 sin halo verde (Wand).
            let home_bg = col([(72.0 + 6.0 * home_t) as u8, (76.0 + 6.0 * home_t) as u8, (83.0 + 6.0 * home_t) as u8]);
            painter.circle_filled(home_center, 20.0, home_bg);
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
            let search_bg = col([(72.0 + 6.0 * search_t) as u8, (76.0 + 6.0 * search_t) as u8, (83.0 + 6.0 * search_t) as u8]);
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
                app.show_help_menu = false;
                app.show_remote_pro_card = false;
                app.show_notifications_popover = false;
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
                .on_hover_text(tr(lang, "Ayuda", "Help"))
                .clicked()
            {
                app.show_help_menu = !app.show_help_menu;
                app.show_profile_menu = false;
                app.show_remote_pro_card = false;
                app.show_notifications_popover = false;
                app.show_search_overlay = false;
                if app.show_help_menu { mark_popover_opened(ctx); }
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
                .on_hover_text(tr(lang, "Aplicación Remote móvil", "Remote mobile app"))
                .clicked()
            {
                // Wand: the devices icon opens the floating "Aplicación Remote PRO" card.
                app.show_remote_pro_card = !app.show_remote_pro_card;
                app.show_help_menu = false;
                app.show_notifications_popover = false;
                app.show_profile_menu = false;
                app.show_search_overlay = false;
                if app.show_remote_pro_card { mark_popover_opened(ctx); }
            }

            let clock_center = egui::pos2(x1 - 366.5, cy);
            let clock_rect = Rect::from_center_size(clock_center, egui::vec2(38.0, 40.0));
            let clock = ui.interact(clock_rect, ui.id().with("topbar_clock"), Sense::click());
            let clock_t = ui.ctx().animate_bool_with_time(clock.id.with("h"), clock.hovered(), if app.motion_enabled() { 0.16 } else { 0.0 });
            if clock_t > 0.01 { painter.circle_filled(clock_center, 14.0 + 1.8 * clock_t, Color32::from_white_alpha((26.0 * clock_t) as u8)); }
            paint_clock_icon(&painter, clock_center);
            if clock
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(tr(lang, "Notificaciones", "Notifications"))
                .clicked()
            {
                app.show_notifications_popover = !app.show_notifications_popover;
                app.show_help_menu = false;
                app.show_remote_pro_card = false;
                app.show_profile_menu = false;
                app.show_search_overlay = false;
                if app.show_notifications_popover { mark_popover_opened(ctx); }
            }

            // Asistencia Demo / Hazte Pro capsule.
            let pill_right = x1 - 159.0;
            let pill_rect = Rect::from_min_size(egui::pos2(pill_right - 144.0, y0 + 14.0), egui::vec2(144.0, 26.0));
            let pill = ui.interact(pill_rect, ui.id().with("topbar_pro"), Sense::click());
            let pill_t = ui.ctx().animate_bool_with_time(pill.id.with("h"), pill.hovered(), if app.motion_enabled() { 0.16 } else { 0.0 });
            if pill_t > 0.01 { painter.rect_filled(pill_rect.expand(1.5 + 3.0 * pill_t), 14.0, Color32::from_rgba_unmultiplied(125, 211, 252, (52.0 * pill_t) as u8)); }
            // Gradiente Wand: #A2AFC3 -> #C6FFFF -> blanco.
            let white_left = pill_rect.left() + 65.0;
            let grad_left = pill_rect.left();
            let _grad_mid = grad_left + 38.0;
            let grad_right = white_left + 6.0;
            painter.rect_filled(pill_rect, 13.0, col([162, 175, 195]));
            let steps = 20;
            for i in 0..steps {
                let t0 = i as f32 / steps as f32;
                let t1 = (i + 1) as f32 / steps as f32;
                let xa = grad_left + (grad_right - grad_left) * t0;
                let xb = grad_left + (grad_right - grad_left) * t1;
                let c = if t0 < 0.55 {
                    lerp_rgb([162, 175, 195], [198, 255, 255], (t0 / 0.55).min(1.0))
                } else {
                    lerp_rgb([198, 255, 255], [255, 255, 255], ((t0 - 0.55) / 0.45).min(1.0))
                };
                painter.rect_filled(
                    Rect::from_min_max(egui::pos2(xa, pill_rect.top() + 1.0), egui::pos2(xb + 0.6, pill_rect.bottom() - 1.0)),
                    0.0,
                    col(c),
                );
            }
            if pill_t > 0.01 {
                painter.rect_filled(pill_rect, 13.0, Color32::from_white_alpha((22.0 * pill_t) as u8));
            }
            painter.rect_filled(
                Rect::from_min_max(egui::pos2(white_left, pill_rect.top()), pill_rect.max),
                13.0,
                Color32::WHITE,
            );
            painter.text(
                egui::pos2(pill_rect.left() + 31.0, pill_rect.center().y - 4.0),
                Align2::CENTER_CENTER,
                "ASISTENCIA",
                fid(6.8, FONT_BOLD),
                Color32::from_rgb(30, 39, 52),
            );
            painter.text(
                egui::pos2(pill_rect.left() + 31.0, pill_rect.center().y + 4.0),
                Align2::CENTER_CENTER,
                "DE CROX",
                fid(6.8, FONT_BOLD),
                Color32::from_rgb(30, 39, 52),
            );
            painter.text(
                egui::pos2((white_left + pill_rect.right()) * 0.5, pill_rect.center().y),
                Align2::CENTER_CENTER,
                "HAZTE PRO",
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
                Stroke::new(1.0_f32, Color32::from_white_alpha(32)),
            );
            }

            // Avatar stays reachable on compact/medium windows; the rest of the cluster folds.
            let avatar_center = egui::pos2(avatar_cx, cy);
            let avatar_rect = Rect::from_center_size(avatar_center, egui::vec2(40.0, 40.0));
            let avatar = ui.interact(avatar_rect, ui.id().with("topbar_avatar"), Sense::click());
            paint_avatar(&painter, avatar_center, avatar.hovered(), app.show_profile_menu);
            if avatar.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                app.show_profile_menu = !app.show_profile_menu;
                app.show_search_overlay = false;
                app.show_help_menu = false;
                app.show_remote_pro_card = false;
                app.show_notifications_popover = false;
                if app.show_profile_menu { mark_popover_opened(ctx); }
            }

            // Custom window controls (minimize / maximize / close), 46 px apart, rounded 46x34.
            let min_cx = x1 - 113.0;
            let max_cx = x1 - 67.0;
            let close_cx = x1 - 21.0;
            let min_rect = Rect::from_center_size(egui::pos2(min_cx, cy), egui::vec2(42.0, 34.0));
            let min_resp = ui.interact(min_rect, ui.id().with("win_min"), Sense::click());
            let min_t = ui.ctx().animate_bool_with_time(min_resp.id.with("h"), min_resp.hovered(), if app.motion_enabled() { 0.12 } else { 0.0 });
            if min_t > 0.01 { painter.rect_filled(min_rect, 8.0, Color32::from_rgba_unmultiplied(64, 69, 79, (255.0 * min_t) as u8)); }
            painter.line_segment(
                [egui::pos2(min_cx - 5.5, cy), egui::pos2(min_cx + 5.5, cy)],
                Stroke::new(1.6_f32, WHITE),
            );
            if min_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }

            let max_rect = Rect::from_center_size(egui::pos2(max_cx, cy), egui::vec2(42.0, 34.0));
            let max_resp = ui.interact(max_rect, ui.id().with("win_max"), Sense::click());
            let max_t = ui.ctx().animate_bool_with_time(max_resp.id.with("h"), max_resp.hovered(), if app.motion_enabled() { 0.12 } else { 0.0 });
            if max_t > 0.01 { painter.rect_filled(max_rect, 8.0, Color32::from_rgba_unmultiplied(64, 69, 79, (255.0 * max_t) as u8)); }
            painter.rect_stroke(
                Rect::from_center_size(egui::pos2(max_cx, cy), egui::vec2(10.0, 10.0)),
                0.0,
                Stroke::new(1.6_f32, WHITE),
                egui::StrokeKind::Inside,
            );
            if max_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                toggle_maximized(ctx);
            }

            let close_rect = Rect::from_center_size(egui::pos2(close_cx, cy), egui::vec2(42.0, 34.0));
            let close_resp = ui.interact(close_rect, ui.id().with("win_close"), Sense::click());
            let close_t = ui.ctx().animate_bool_with_time(close_resp.id.with("h"), close_resp.hovered(), if app.motion_enabled() { 0.12 } else { 0.0 });
            if close_t > 0.01 { painter.rect_filled(close_rect, 8.0, Color32::from_rgba_unmultiplied(196, 43, 28, (255.0 * close_t) as u8)); }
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

fn paint_external_arrow(painter: &Painter, c: Pos2, ink: Color32) {
    painter.line_segment([c + Vec2::new(-4.0, 4.0), c + Vec2::new(4.0, -4.0)], Stroke::new(1.5_f32, ink));
    painter.line_segment([c + Vec2::new(-2.0, -4.0), c + Vec2::new(4.0, -4.0)], Stroke::new(1.5_f32, ink));
    painter.line_segment([c + Vec2::new(4.0, -4.0), c + Vec2::new(4.0, 2.0)], Stroke::new(1.5_f32, ink));
}

fn popover_row(ui: &mut Ui, _id: &str, label: &str, kind: &str, ext: bool, badge_new: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter().clone();
    if resp.hovered() {
        p.rect_filled(r, 8.0, Color32::from_white_alpha(22));
    }
    paint_profile_icon(&p, Pos2::new(r.left() + 22.0, r.center().y), kind, WHITE);
    let lg = p.layout_no_wrap(label.to_string(), fid(14.5, FONT_SEMI), WHITE);
    let lw = lg.size().x;
    p.galley(Pos2::new(r.left() + 48.0, r.center().y - lg.size().y * 0.5), lg, WHITE);
    if badge_new {
        let g = p.layout_no_wrap("NUEVO".to_string(), fid(9.2, FONT_BOLD), col([19, 22, 27]));
        let bw = g.size().x + 12.0;
        let br = Rect::from_min_size(Pos2::new(r.left() + 48.0 + lw + 10.0, r.center().y - 9.0), Vec2::new(bw, 18.0));
        p.rect_filled(br, 4.0, col([242, 244, 247]));
        p.galley(Pos2::new(br.left() + 6.0, br.center().y - g.size().y * 0.5), g, col([19, 22, 27]));
    }
    if ext {
        paint_external_arrow(&p, Pos2::new(r.right() - 16.0, r.center().y), WHITE);
    }
    resp.clicked()
}

fn copy_feedback_template(app: &mut CroxApp, ctx: &egui::Context, prefix: &str, toast_es: &str, toast_en: &str) {
    let lang = app.lang();
    let text = format!("Crox {} · {}: ", env!("CARGO_PKG_VERSION"), prefix);
    ctx.copy_text(text);
    app.notify(tr(lang, toast_es, toast_en), false);
}

/// Menú desplegable del botón "?" (Ayuda), estilo Wand 12.82.
fn render_help_menu(app: &mut CroxApp, ctx: &egui::Context) {
    if !app.show_help_menu {
        return;
    }
    let lang = app.lang();
    let motion = app.motion_enabled();
    let open_t = ctx.animate_bool_with_time(egui::Id::new("crox_help_menu_open"), true, if motion { 0.16 } else { 0.0 });
    if open_t < 1.0 { ctx.request_repaint(); }
    let slide = (1.0 - open_t) * 8.0;
    let screen = ctx.screen_rect();
    let x1 = screen.right();
    let width = 320.0_f32.min((screen.width() - 24.0).max(220.0));
    let help_cx = x1 - 446.5;
    let left = (help_cx - 38.0).clamp(12.0, (screen.width() - width - 12.0).max(12.0));
    let top = 64.0 + slide;
    let mut close = false;
    let mut action: Option<&'static str> = None;

    egui::Area::new(egui::Id::new("crox_help_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::ZERO)
        .fade_in(false)
        .show(ctx, |ui| {
            if !popover_just_opened(ctx) && ui.allocate_rect(screen, Sense::click()).clicked() { close = true; }
        });

    egui::Area::new(egui::Id::new("crox_help_menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(left, top))
        .fade_in(false)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(58, 61, 67, 250))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 30)))
                .corner_radius(CornerRadius::same(16))
                .inner_margin(Margin::symmetric(10, 10))
                .show(ui, |ui| {
                    ui.set_width(width - 20.0);
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    // Cabecera con el nombre del juego si hay una ruta de juego activa.
                    let mut title: Option<String> = None;
                    if let Route::Game(gid) = &app.route {
                        if let Some(g) = app.state.find_game(gid) {
                            title = Some(g.title.to_uppercase());
                        }
                    }
                    if let Some(t) = title {
                        let g = crate::ui::truncated_galley(ui.painter(), &t, fid(11.4, FONT_BOLD), Color32::from_rgb(240, 242, 245), width - 44.0);
                        let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), Sense::hover());
                        ui.painter().galley(egui::pos2(r.left() + 18.0, r.center().y - g.size().y * 0.5), g, WHITE);
                    } else {
                        ui.add_space(6.0);
                    }
                    if popover_row(ui, "problem", tr(lang, "Informar de un problema", "Report a problem"), "bug", false, true) { action = Some("problem"); }
                    if popover_row(ui, "suggest", tr(lang, "Sugerir un mod", "Suggest a mod"), "gamepad", false, false) { action = Some("suggest"); }
                    ui.add_space(8.0);
                    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), Sense::hover());
                    ui.painter().text(egui::pos2(r.left() + 18.0, r.center().y), Align2::LEFT_CENTER, tr(lang, "GENERAL", "GENERAL"), fid(11.0, FONT_BOLD), Color32::from_rgb(232, 234, 238));
                    if popover_row(ui, "feedback", tr(lang, "Enviar comentarios", "Send feedback"), "chat", false, false) { action = Some("feedback"); }
                    if popover_row(ui, "feature", tr(lang, "Solicitud de función", "Feature request"), "bulb", false, false) { action = Some("feature"); }
                    if popover_row(ui, "diagnostics", tr(lang, "Diagnóstico de entorno", "Environment diagnostics"), "bug", false, false) { action = Some("diagnostics"); }
                });
        });

    if let Some(act) = action {
        close = true;
        match act {
            "problem" => copy_feedback_template(app, ctx, "Informe de problema", "Plantilla de informe copiada al portapapeles.", "Report template copied to the clipboard."),
            "suggest" => copy_feedback_template(app, ctx, "Sugerencia de mod", "Plantilla de sugerencia copiada al portapapeles.", "Mod suggestion template copied to the clipboard."),
            "feedback" => copy_feedback_template(app, ctx, "Comentarios", "Plantilla de comentarios copiada al portapapeles.", "Feedback template copied to the clipboard."),
            "diagnostics" => { app.show_diagnostics_modal = true; }
            _ => copy_feedback_template(app, ctx, "Solicitud de función", "Plantilla de solicitud copiada al portapapeles.", "Feature request template copied to the clipboard."),
        }
    }
    if close {
        app.show_help_menu = false;
    }
}

/// Tarjeta flotante "Aplicación Remote PRO" (516x187, arriba a la derecha) del botón de dispositivos.
fn render_remote_pro_card(app: &mut CroxApp, ctx: &egui::Context) {
    if !app.show_remote_pro_card {
        return;
    }
    let lang = app.lang();
    let motion = app.motion_enabled();
    let open_t = ctx.animate_bool_with_time(egui::Id::new("crox_remote_pro_card_open"), true, if motion { 0.16 } else { 0.0 });
    if open_t < 1.0 { ctx.request_repaint(); }
    let slide = (1.0 - open_t) * 8.0;
    let screen = ctx.screen_rect();
    let width = 516.0_f32.min((screen.width() - 24.0).max(300.0));
    let height = 187.0_f32;
    let left = screen.right() - 24.0 - width;
    let top = 64.0 + slide;
    let mut close = false;
    let mut go_pro = false;

    egui::Area::new(egui::Id::new("crox_remote_card_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::ZERO)
        .fade_in(false)
        .show(ctx, |ui| {
            if !popover_just_opened(ctx) && ui.allocate_rect(screen, Sense::click()).clicked() { close = true; }
        });

    egui::Area::new(egui::Id::new("crox_remote_pro_card"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(left, top))
        .fade_in(false)
        .show(ctx, |ui| {
            let (panel, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
            let p = ui.painter().clone();
            p.rect_filled(panel.translate(Vec2::new(0.0, 10.0)), 16.0, Color32::from_black_alpha(90));
            p.rect_filled(panel, 14.0, col([46, 46, 48]));
            p.rect_stroke(panel, 14.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 26)), egui::StrokeKind::Inside);
            let tx = panel.left() + 22.0;
            let ty = panel.top() + 16.0;
            p.text(egui::pos2(tx, ty), Align2::LEFT_TOP, tr(lang, "Aplicación", "Remote"), fid(21.0, FONT_BOLD), Color32::WHITE);
            p.text(egui::pos2(tx, ty + 24.0), Align2::LEFT_TOP, tr(lang, "Remote", "App"), fid(21.0, FONT_BOLD), Color32::WHITE);
            let word = if lang == crox_core::model::Language::Es { "Remote" } else { "App" };
            let ww = p.layout_no_wrap(word.to_string(), fid(21.0, FONT_BOLD), Color32::WHITE).size().x;
            let badge = Rect::from_min_size(egui::pos2(tx + ww + 10.0, ty + 30.0), egui::vec2(28.0, 15.0));
            p.rect_filled(badge, 4.0, col([146, 120, 255]));
            p.text(badge.center(), Align2::CENTER_CENTER, "PRO", fid(8.2, FONT_BOLD), Color32::WHITE);
            p.text(egui::pos2(tx, ty + 56.0), Align2::LEFT_TOP, tr(lang, "¡No más alt-tab! Gestiona tus mods", "No more alt-tab! Manage your mods"), fid(11.4, FONT_SEMI), col([230, 232, 236]));
            p.text(egui::pos2(tx, ty + 71.0), Align2::LEFT_TOP, tr(lang, "y accede a mapas sobre la marcha.", "and access maps on the go."), fid(11.4, FONT_SEMI), col([230, 232, 236]));

            // Botón píldora blanca "Cámbiate a Pro →".
            let btn = Rect::from_min_size(egui::pos2(tx, ty + 100.0), egui::vec2(152.0, 32.0));
            let btn_resp = ui.interact(btn, ui.id().with("crox_remote_card_cta"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            p.rect_filled(btn, 16.0, if btn_resp.hovered() { col([232, 236, 242]) } else { col([244, 246, 249]) });
            p.text(btn.center(), Align2::CENTER_CENTER, tr(lang, "Cámbiate a Pro  →", "Upgrade to Pro  →"), fid(12.4, FONT_BOLD), col([18, 20, 24]));
            if btn_resp.clicked() { go_pro = true; }

            // Ilustración vectorial de móvil (sin recursos externos).
            let img_w = (width - 22.0 * 2.0 - 232.0 - 16.0).clamp(120.0, 262.0);
            let img = Rect::from_min_size(egui::pos2(panel.right() - 22.0 - img_w, panel.top() + 22.0), egui::vec2(img_w, height - 44.0));
            p.rect_filled(img, 10.0, col([32, 35, 41]));
            for i in 0..10 {
                let t = i as f32 / 9.0;
                let b = Rect::from_min_max(egui::pos2(img.left(), img.top() + img.height() * t), egui::pos2(img.right(), img.top() + img.height() * (t + 0.12)));
                p.rect_filled(b, 0.0, Color32::from_rgba_unmultiplied((40.0 + 30.0 * t) as u8, (44.0 + 26.0 * t) as u8, (54.0 + 14.0 * t) as u8, 255));
            }
            let pc = img.center();
            let phone = Rect::from_center_size(pc + Vec2::new(18.0, 2.0), Vec2::new(78.0, img.height() - 6.0));
            p.rect_filled(phone, 11.0, col([16, 18, 22]));
            p.rect_stroke(phone, 11.0, Stroke::new(1.4_f32, col([118, 124, 136])), egui::StrokeKind::Inside);
            let scr = phone.shrink2(Vec2::new(4.0, 7.0));
            p.rect_filled(scr, 8.0, col([30, 34, 42]));
            p.rect_filled(Rect::from_center_size(egui::pos2(phone.center().x, scr.top() + 7.0), Vec2::new(24.0, 3.0)), 1.5, col([70, 76, 88]));
            for row in 0..5 {
                let ry = scr.top() + 18.0 + row as f32 * 15.0;
                p.rect_filled(Rect::from_min_size(egui::pos2(scr.left() + 8.0, ry), Vec2::new(26.0, 5.0)), 2.0, col([86, 92, 104]));
                let sw = Rect::from_min_size(egui::pos2(scr.right() - 24.0, ry), Vec2::new(16.0, 7.0));
                p.rect_filled(sw, 3.5, if row % 2 == 0 { col([58, 214, 226]) } else { col([66, 72, 84]) });
                p.circle_filled(egui::pos2(if row % 2 == 0 { sw.right() - 3.5 } else { sw.left() + 3.5 }, sw.center().y), 2.4, Color32::WHITE);
            }
            // Mano estilizada sujetando el teléfono.
            let hand = col([164, 122, 96]);
            p.circle_filled(egui::pos2(phone.left() - 4.0, phone.center().y + 14.0), 13.0, hand);
            p.circle_filled(egui::pos2(phone.left() - 12.0, phone.center().y + 6.0), 9.0, hand);
            p.circle_filled(egui::pos2(phone.left() + 2.0, phone.center().y + 30.0), 11.0, col([140, 102, 80]));

            // Botón cerrar (x) arriba a la derecha.
            let close_c = egui::pos2(panel.right() - 22.0, panel.top() + 22.0);
            let close_rect = Rect::from_center_size(close_c, egui::vec2(26.0, 26.0));
            let close_resp = ui.interact(close_rect, ui.id().with("crox_remote_card_close"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            p.circle_filled(close_c, 12.0, if close_resp.hovered() { col([92, 92, 96]) } else { col([68, 68, 72]) });
            p.line_segment([close_c + Vec2::new(-4.0, -4.0), close_c + Vec2::new(4.0, 4.0)], Stroke::new(1.6_f32, Color32::WHITE));
            p.line_segment([close_c + Vec2::new(4.0, -4.0), close_c + Vec2::new(-4.0, 4.0)], Stroke::new(1.6_f32, Color32::WHITE));
            if close_resp.clicked() { close = true; }
        });

    if go_pro {
        app.show_pro_modal = true;
        close = true;
    }
    if close {
        app.show_remote_pro_card = false;
    }
}

/// Popover de notificaciones del botón de reloj (alarm).
fn render_notifications_popover(app: &mut CroxApp, ctx: &egui::Context) {
    if !app.show_notifications_popover {
        return;
    }
    let lang = app.lang();
    let motion = app.motion_enabled();
    let open_t = ctx.animate_bool_with_time(egui::Id::new("crox_notifications_popover_open"), true, if motion { 0.16 } else { 0.0 });
    if open_t < 1.0 { ctx.request_repaint(); }
    let slide = (1.0 - open_t) * 8.0;
    let screen = ctx.screen_rect();
    let width = 344.0_f32.min((screen.width() - 24.0).max(240.0));
    let clock_cx = screen.right() - 366.5;
    let left = (clock_cx - width + 34.0).clamp(12.0, (screen.width() - width - 12.0).max(12.0));
    let top = 64.0 + slide;
    let mut close = false;
    let mut open_settings = false;
    let notes: Vec<String> = app.notif_history.iter().rev().take(6).cloned().collect();

    egui::Area::new(egui::Id::new("crox_notifications_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::ZERO)
        .fade_in(false)
        .show(ctx, |ui| {
            if !popover_just_opened(ctx) && ui.allocate_rect(screen, Sense::click()).clicked() { close = true; }
        });

    egui::Area::new(egui::Id::new("crox_notifications_popover"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(left, top))
        .fade_in(false)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(42, 45, 52, 250))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 30)))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_width(width - 28.0);
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    let (hr, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), Sense::hover());
                    let p = ui.painter().clone();
                    p.text(egui::pos2(hr.left() + 2.0, hr.center().y), Align2::LEFT_CENTER, tr(lang, "Notificaciones", "Notifications"), fid(16.5, FONT_BOLD), WHITE);
                    let (dr, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
                    p.rect_filled(dr, 0.0, Color32::from_white_alpha(26));
                    ui.add_space(8.0);
                    if notes.is_empty() {
                        let (er, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 46.0), Sense::hover());
                        p.circle_stroke(egui::pos2(er.center().x, er.center().y), 11.0, Stroke::new(1.6_f32, col([150, 156, 166])));
                        p.line_segment([egui::pos2(er.center().x, er.center().y - 6.0), egui::pos2(er.center().x, er.center().y)], Stroke::new(1.6_f32, col([150, 156, 166])));
                        p.line_segment([egui::pos2(er.center().x, er.center().y), egui::pos2(er.center().x + 4.0, er.center().y + 2.5)], Stroke::new(1.6_f32, col([150, 156, 166])));
                        ui.add_space(4.0);
                        let (tr1, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), Sense::hover());
                        p.text(egui::pos2(tr1.center().x, tr1.center().y), Align2::CENTER_CENTER, tr(lang, "No tienes notificaciones nuevas", "You have no new notifications"), fid(13.0, FONT_SEMI), col([230, 232, 236]));
                        let (tr2, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), Sense::hover());
                        p.text(egui::pos2(tr2.center().x, tr2.center().y), Align2::CENTER_CENTER, tr(lang, "Te avisaremos de actualizaciones de juegos y novedades.", "We'll let you know about game updates and news."), fid(11.2, FONT_SEMI), col([156, 162, 172]));
                    } else {
                        for note in &notes {
                            let g = p.layout(note.clone(), fid(12.4, FONT_SEMI), col([226, 229, 234]), ui.available_width() - 22.0);
                            let h = (g.size().y + 14.0).max(34.0);
                            let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), Sense::hover());
                            p.circle_filled(egui::pos2(r.left() + 6.0, r.top() + 14.0), 3.0, col([72, 214, 232]));
                            p.galley(egui::pos2(r.left() + 18.0, r.top() + 6.0), g, col([226, 229, 234]));
                        }
                    }
                    ui.add_space(8.0);
                    let (dr2, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().rect_filled(dr2, 0.0, Color32::from_white_alpha(26));
                    let (fr, fr_resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 38.0), Sense::click());
                    let fr_resp = fr_resp.on_hover_cursor(CursorIcon::PointingHand);
                    if fr_resp.hovered() { ui.painter().rect_filled(fr, 8.0, Color32::from_white_alpha(20)); }
                    paint_profile_icon(ui.painter(), egui::pos2(fr.left() + 16.0, fr.center().y), "gear", WHITE);
                    ui.painter().text(egui::pos2(fr.left() + 40.0, fr.center().y), Align2::LEFT_CENTER, tr(lang, "Configurar notificaciones", "Notification settings"), fid(14.0, FONT_SEMI), WHITE);
                    if fr_resp.clicked() { open_settings = true; }
                });
        });

    if open_settings {
        app.settings_section = crate::app::SettingsSection::Notifications;
        app.show_settings_overlay = true;
        close = true;
    }
    if close {
        app.show_notifications_popover = false;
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
            if ids.len() >= 4 { break; }
        }
        let from_sessions: Vec<usize> = ids.iter().filter_map(|id| app.state.games.iter().position(|g| &g.id == id)).collect();
        if from_sessions.is_empty() {
            // Sin historial de sesiones: los primeros juegos de la biblioteca como "recientes".
            (0..app.state.games.len().min(4)).collect()
        } else {
            from_sessions
        }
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

fn paint_avatar(painter: &egui::Painter, c: Pos2, hovered: bool, bright: bool) {
    if bright {
        let ring = Color32::from_rgb(232, 236, 242);
        let face_bg = Color32::from_rgb(56, 61, 70);
        let mark = Color32::from_rgb(240, 243, 248);
        painter.circle_filled(c, 14.0, face_bg);
        painter.circle_stroke(c, 14.0, Stroke::new(1.6_f32, ring));
        painter.circle_filled(c + egui::vec2(-3.8, -1.8), 1.45, mark);
        painter.circle_filled(c + egui::vec2(3.8, -1.8), 1.45, mark);
        painter.add(Shape::line(
            vec![c + egui::vec2(-4.2, 3.0), c + egui::vec2(0.0, 4.6), c + egui::vec2(4.2, 3.0)],
            Stroke::new(1.5_f32, mark),
        ));
    } else {
        painter.circle_filled(c, 16.0, if hovered { col([88, 92, 100]) } else { col([72, 76, 83]) });
        painter.circle_filled(c, 13.2, col([44, 48, 55]));
        painter.circle_filled(c, 11.2, col([33, 37, 43]));
        let face = if hovered { col([226, 230, 236]) } else { col([172, 178, 188]) };
        painter.circle_filled(c + egui::vec2(-3.8, -1.8), 1.25, face);
        painter.circle_filled(c + egui::vec2(3.8, -1.8), 1.25, face);
        painter.add(Shape::line(
            vec![c + egui::vec2(-4.2, 3.0), c + egui::vec2(0.0, 4.6), c + egui::vec2(4.2, 3.0)],
            Stroke::new(1.3_f32, face),
        ));
        painter.circle_stroke(c, 14.6, Stroke::new(1.5_f32, if hovered { col([148, 154, 164]) } else { col([116, 121, 130]) }));
    }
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

    render_help_menu(app, ctx);
    render_remote_pro_card(app, ctx);
    render_notifications_popover(app, ctx);
    render_profile_menu(app, ctx);
    crate::ui::lua_console::render(app, ctx);
    crate::ui::diagnostics::render(app, ctx);
    crate::ui::game_tools::render(app, ctx);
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
    Settings,
}

fn mark_popover_opened(ctx: &egui::Context) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("crox_popover_opened_at"), now));
}

fn popover_just_opened(ctx: &egui::Context) -> bool {
    let now = ctx.input(|i| i.time);
    ctx.data(|d| d.get_temp::<f64>(egui::Id::new("crox_popover_opened_at")))
        .map(|t| (now - t).abs() < 0.001)
        .unwrap_or(false)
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
    let ink = WHITE;
    let menu_ctx = ctx.clone();
    let screen = ctx.screen_rect();
    let mut action: Option<ProfileAction> = None;
    let mut close = false;

    egui::Area::new(egui::Id::new("crox_profile_menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::ZERO)
        .fade_in(false)
        .show(ctx, |ui| {
            let (backdrop, back_resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let p = ui.painter().clone();
            let _ = backdrop;
            if !popover_just_opened(ctx) && back_resp.clicked() {
                close = true;
            }
            let width = 290.0;
            let height = 336.0;
            let rect = Rect::from_min_size(
                Pos2::new(screen.right() - 42.0 - width, 60.0 + slide),
                Vec2::new(width, height),
            );
            // Consume clicks on padding/dividers inside the menu so they never dismiss it.
            let _ = ui.interact(rect, ui.id().with("crox_profile_panel_hit"), Sense::click());
            // Layered drop shadow for clear elevation over any page.
            p.rect_filled(rect.translate(Vec2::new(0.0, 12.0)).expand(3.0), 18.0, Color32::from_black_alpha(96));
            p.rect_filled(rect.translate(Vec2::new(0.0, 4.0)), 16.0, Color32::from_black_alpha(128));
            // Cristal gris translúcido (#535459 aprox.) con brillo superior tipo Wand.
            p.rect_filled(rect, 16.0, Color32::from_rgba_unmultiplied(80, 82, 88, 246));
            let sheen = Rect::from_min_size(rect.min + Vec2::new(1.0, 1.0), Vec2::new(rect.width() - 2.0, rect.height() * 0.48));
            p.rect_filled(sheen, 15.0, Color32::from_rgba_unmultiplied(118, 120, 126, 78));
            p.rect_stroke(rect, 16.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 28)), egui::StrokeKind::Inside);

            let inner_l = rect.left() + 8.0;
            let inner_r = rect.right() - 8.0;
            let text_x = rect.left() + 56.0;
            let divider_col = Color32::from_rgba_unmultiplied(255, 255, 255, 24);
            let mut y = rect.top() + 8.0;

            let draw_row = |ui: &mut Ui, y: f32, h: f32, id: &str, label: &str, kind: &str, ext: bool, accent: bool, action_value: ProfileAction, action_out: &mut Option<ProfileAction>| {
                let r = Rect::from_min_size(Pos2::new(inner_l, y), Vec2::new(inner_r - inner_l, h));
                let resp = ui.interact(r, ui.id().with(("crox_profile_item", id)), Sense::click());
                let painter = ui.painter().clone();
                let hv = menu_ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), if motion { 0.14 } else { 0.0 });
                if hv > 0.01 {
                    painter.rect_filled(r, 8.0, Color32::from_white_alpha((18.0 * hv) as u8));
                }
                let cy = r.center().y;
                if kind == "profile" {
                    paint_avatar(&painter, Pos2::new(rect.left() + 30.0, cy), false, true);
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
            p.line_segment([Pos2::new(inner_l + 6.0, y + 8.0), Pos2::new(inner_r - 6.0, y + 8.0)], Stroke::new(1.0_f32, divider_col));
            y += 16.0;
            draw_row(ui, y, 38.0, "help", tr(lang, "Ayuda", "Help"), "help", true, false, ProfileAction::Help, &mut action);
            y += 38.0;
            draw_row(ui, y, 38.0, "steam", tr(lang, "Conectar a Steam", "Connect to Steam"), "steam", false, false, ProfileAction::Steam, &mut action);
            y += 38.0;
            draw_row(ui, y, 38.0, "discord", "Discord", "discord", true, false, ProfileAction::Discord, &mut action);
            y += 38.0;
            draw_row(ui, y, 38.0, "rewards", tr(lang, "Recompensas", "Rewards"), "celebration", false, false, ProfileAction::Rewards, &mut action);
            y += 38.0;
            draw_row(ui, y, 38.0, "feedback", tr(lang, "Compartir comentarios", "Share feedback"), "chat", false, false, ProfileAction::Feedback, &mut action);
            y += 38.0;
            p.line_segment([Pos2::new(inner_l + 6.0, y + 8.0), Pos2::new(inner_r - 6.0, y + 8.0)], Stroke::new(1.0_f32, divider_col));
            y += 16.0;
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
                ctx.open_url(egui::OpenUrl::new_tab("https://dreftian.github.io/Crox/"));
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
            painter.circle_filled(c + Vec2::new(-3.6, -0.5), 1.8, PROFILE_MENU_BG);
            painter.circle_filled(c + Vec2::new(3.6, -0.5), 1.8, PROFILE_MENU_BG);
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
            painter.circle_filled(c, 2.3, PROFILE_MENU_BG);
        }
        "celebration" => {
            // Confeti (Recompensas).
            painter.line_segment([c + Vec2::new(-6.0, 5.0), c + Vec2::new(-1.0, -3.0)], s);
            painter.line_segment([c + Vec2::new(-1.0, -3.0), c + Vec2::new(4.0, 4.0)], s);
            painter.line_segment([c + Vec2::new(-1.0, -3.0), c + Vec2::new(5.0, -7.0)], s);
            painter.circle_filled(c + Vec2::new(5.0, 3.0), 1.4, color);
            painter.circle_filled(c + Vec2::new(-6.0, -5.0), 1.2, color);
        }
        "bug" => {
            // Escarabajo (Informar de un problema).
            painter.circle_stroke(c + Vec2::new(0.0, 1.0), 5.0, s);
            painter.line_segment([c + Vec2::new(0.0, -4.0), c + Vec2::new(0.0, 6.0)], Stroke::new(1.4_f32, color));
            painter.line_segment([c + Vec2::new(-5.0, -3.0), c + Vec2::new(-7.0, -5.0)], Stroke::new(1.4_f32, color));
            painter.line_segment([c + Vec2::new(5.0, -3.0), c + Vec2::new(7.0, -5.0)], Stroke::new(1.4_f32, color));
            painter.line_segment([c + Vec2::new(-5.5, 1.0), c + Vec2::new(-8.5, 1.0)], Stroke::new(1.4_f32, color));
            painter.line_segment([c + Vec2::new(5.5, 1.0), c + Vec2::new(8.5, 1.0)], Stroke::new(1.4_f32, color));
            painter.line_segment([c + Vec2::new(-4.5, 4.5), c + Vec2::new(-6.5, 7.0)], Stroke::new(1.4_f32, color));
            painter.line_segment([c + Vec2::new(4.5, 4.5), c + Vec2::new(6.5, 7.0)], Stroke::new(1.4_f32, color));
        }
        "gamepad" => {
            // Mando (Sugerir un mod).
            painter.rect_stroke(Rect::from_center_size(c + Vec2::new(0.0, 0.5), Vec2::new(17.0, 10.0)), 4.5, s, egui::StrokeKind::Inside);
            painter.line_segment([c + Vec2::new(-5.0, 0.5), c + Vec2::new(-1.5, 0.5)], Stroke::new(1.4_f32, color));
            painter.line_segment([c + Vec2::new(-3.25, -1.75), c + Vec2::new(-3.25, 2.75)], Stroke::new(1.4_f32, color));
            painter.circle_filled(c + Vec2::new(3.0, -0.8), 1.1, color);
            painter.circle_filled(c + Vec2::new(5.2, 1.2), 1.1, color);
        }
        "bulb" => {
            // Bombilla (Solicitud de función).
            painter.circle_stroke(c + Vec2::new(0.0, -2.0), 5.2, s);
            painter.line_segment([c + Vec2::new(-2.8, 4.4), c + Vec2::new(2.8, 4.4)], Stroke::new(1.5_f32, color));
            painter.line_segment([c + Vec2::new(-1.8, 6.8), c + Vec2::new(1.8, 6.8)], Stroke::new(1.5_f32, color));
            painter.line_segment([c + Vec2::new(-2.4, 1.2), c + Vec2::new(-3.0, 3.8)], Stroke::new(1.5_f32, color));
            painter.line_segment([c + Vec2::new(2.4, 1.2), c + Vec2::new(3.0, 3.8)], Stroke::new(1.5_f32, color));
        }
        _ => {}
    }
}
