use std::fmt::Write as _;

use crox_core::i18n::tr;
use crox_core::model::{CloseBehavior, FocusDotColor, FocusDotStyle, Language, SoundPack};
use crox_core::WandTheme;
use crox_process::AudioCue;
use egui::{Align2, Color32, CornerRadius, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::{AccountSub, CroxApp, SettingsSection};
use crate::ui::{col, fid, truncated_galley, FONT_BOLD, FONT_EXTRA, FONT_SEMI, FONT_UI};

const WHITE: Color32 = Color32::from_rgb(242, 244, 247);
const MUTED: Color32 = Color32::from_rgb(154, 161, 172);
const ROW_LINE: [u8; 3] = [36, 42, 51];
// Paleta medida en vivo sobre Wand 12.82.0 (10_config_*.png)
const PANEL: [u8; 3] = [13, 15, 18]; // #0d0f12
const RAIL_BG: [u8; 3] = [19, 20, 23]; // #131417

const SECTIONS: [(SettingsSection, &str, &str); 7] = [
    (SettingsSection::General, "General", "General"),
    (SettingsSection::Personalization, "Personalización", "Personalization"),
    (SettingsSection::Highlights, "Momentos destacados", "Highlights"),
    (SettingsSection::Sessions, "Historial de sesiones", "Session history"),
    (SettingsSection::Accessibility, "Accesibilidad", "Accessibility"),
    (SettingsSection::Account, "Mi cuenta", "My account"),
    (SettingsSection::Notifications, "Notificaciones", "Notifications"),
];

/// Legacy in-page settings route: offers direct access to the full overlay used by Wand.
pub fn render(app: &mut CroxApp, ui: &mut Ui) {
    let p = app.palette();
    let lang = app.lang();
    egui::Frame::new()
        .fill(col(p.surface))
        .stroke(Stroke::new(1.0_f32, col(p.border)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(24))
        .show(ui, |ui| {
            ui.label(RichText::new(tr(lang, "Configuración", "Settings")).size(28.0).strong());
            ui.add_space(6.0);
            ui.label(RichText::new(tr(lang, "La configuración completa de Crox se abre como un panel superpuesto, igual que en Wand.", "Crox's full configuration opens as an overlay panel, just like Wand.")).color(col(p.text_muted)).size(13.0));
            ui.add_space(14.0);
            if crate::ui::accent_button(ui, &p, tr(lang, "Abrir configuración", "Open settings"), Vec2::new(190.0, 36.0)) {
                app.settings_section = SettingsSection::General;
                app.show_settings_overlay = true;
            }
        });
}

pub fn render_overlay(app: &mut CroxApp, ctx: &egui::Context) {
    if !app.show_settings_overlay {
        return;
    }
    let lang = app.lang();
    let screen = ctx.screen_rect();
    let mut changed = false;
    let mut requested_close = false;

    egui::Area::new(egui::Id::new("crox_settings_overlay"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::ZERO)
        .interactable(true)
        .show(ctx, |ui| {
            let (full, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            let painter = ui.painter().clone();
            // Wand 12.82 opens Settings as a full-window sheet (topbar hidden), with a
            // 308 px navigation rail and a 710 px content column.
            let panel = full;
            painter.rect_filled(panel, 0.0, col(PANEL));
            let compact = panel.width() < 980.0;
            let sep_x = panel.left() + 308.0;
            if !compact {
                painter.rect_filled(Rect::from_min_max(panel.left_top(), Pos2::new(sep_x, panel.bottom())), 0.0, col(RAIL_BG));
                painter.line_segment([Pos2::new(sep_x, panel.top()), Pos2::new(sep_x, panel.bottom())], Stroke::new(1.0_f32, col([31, 34, 40])));
            }

            let close_c = if compact {
                Pos2::new(panel.right() - 28.0, panel.top() + 28.0)
            } else {
                Pos2::new(panel.right() - 34.0, panel.top() + 52.0)
            };
            let close_r = Rect::from_center_size(close_c, Vec2::new(32.0, 32.0));
            let close = ui.interact(close_r, ui.id().with("crox_settings_close"), Sense::click());
            painter.circle_filled(close_c, 15.0, if close.hovered() { col([66, 73, 84]) } else { col([43, 49, 58]) });
            let xc = if close.hovered() { Color32::WHITE } else { col([215, 220, 228]) };
            painter.line_segment([close_c + Vec2::new(-4.5, -4.5), close_c + Vec2::new(4.5, 4.5)], Stroke::new(1.7_f32, xc));
            painter.line_segment([close_c + Vec2::new(4.5, -4.5), close_c + Vec2::new(-4.5, 4.5)], Stroke::new(1.7_f32, xc));
            if close.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                requested_close = true;
            }

            let scroll_rect;
            if compact {
                // Window narrower than a desktop sheet: keep the same controls and move
                // the section rail into a horizontally scrollable chip row.
                painter.text(Pos2::new(panel.left() + 18.0, panel.top() + 28.0), Align2::LEFT_CENTER, tr(lang, "Configuración", "Settings"), fid(18.0, FONT_BOLD), WHITE);
                painter.text(Pos2::new(panel.right() - 58.0, panel.top() + 28.0), Align2::RIGHT_CENTER, format!("v{}", env!("CARGO_PKG_VERSION")), fid(11.0, FONT_SEMI), col([170, 176, 187]));
                let nav_rect = Rect::from_min_max(Pos2::new(panel.left() + 14.0, panel.top() + 48.0), Pos2::new(panel.right() - 14.0, panel.top() + 86.0));
                let mut nav_ui = ui.new_child(egui::UiBuilder::new().max_rect(nav_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
                nav_ui.set_clip_rect(nav_rect);
                egui::ScrollArea::horizontal()
                    .id_salt("crox_settings_nav_scroll")
                    .auto_shrink([false, false])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(&mut nav_ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                        ui.horizontal(|ui| {
                            for (i, (sec, es, en)) in SECTIONS.iter().enumerate() {
                                let label = tr(lang, es, en);
                                let w = 24.0 + label.chars().count() as f32 * 7.1;
                                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
                                let active = app.settings_section == *sec;
                                let bg = if active { col([61, 66, 76]) } else if resp.hovered() { Color32::from_white_alpha(10) } else { Color32::TRANSPARENT };
                                if bg != Color32::TRANSPARENT {
                                    ui.painter().rect_filled(rect, 9.0, bg);
                                }
                                let color = if active { WHITE } else if resp.hovered() { col([218, 222, 230]) } else { col([166, 172, 183]) };
                                ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, fid(12.5, if active { FONT_BOLD } else { FONT_SEMI }), color);
                                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    app.settings_section = *sec;
                                }
                                let _ = i;
                            }
                        });
                    });
                scroll_rect = Rect::from_min_max(Pos2::new(panel.left() + 16.0, panel.top() + 98.0), Pos2::new(panel.right() - 16.0, panel.bottom() - 14.0));
            } else {
                let nav_x = panel.left() + 38.0;
                let mut ny = panel.top() + 68.0;
                for (i, (sec, es, en)) in SECTIONS.iter().enumerate() {
                    let rect = Rect::from_min_size(Pos2::new(nav_x, ny), Vec2::new(236.0, 30.0));
                    let resp = ui.interact(rect, ui.id().with(("crox_settings_nav", i)), Sense::click());
                    let active = app.settings_section == *sec;
                    if resp.hovered() && !active {
                        painter.rect_filled(rect, 8.0, Color32::from_white_alpha(7));
                    }
                    let label = tr(lang, es, en).to_string();
                    let color = if active { WHITE } else if resp.hovered() { col([214, 219, 227]) } else { col([166, 172, 183]) };
                    let text_x = if *sec == SettingsSection::Account {
                        // Indicador vectorial (triángulo) para evitar glifos ausentes en la fuente de la app.
                        let c = Pos2::new(rect.left() + 6.0, rect.center().y);
                        let pts = if app.settings_account_expanded {
                            vec![c + Vec2::new(-4.2, -2.2), c + Vec2::new(4.2, -2.2), c + Vec2::new(0.0, 3.6)]
                        } else {
                            vec![c + Vec2::new(-2.4, -4.2), c + Vec2::new(-2.4, 4.2), c + Vec2::new(3.8, 0.0)]
                        };
                        painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
                        rect.left() + 20.0
                    } else {
                        rect.left()
                    };
                    painter.text(Pos2::new(text_x, rect.center().y), Align2::LEFT_CENTER, label, fid(15.0, if active { FONT_BOLD } else { FONT_SEMI }), color);
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        if *sec == SettingsSection::Account {
                            app.settings_account_expanded = !app.settings_account_expanded;
                            app.settings_section = SettingsSection::Account;
                        } else {
                            app.settings_section = *sec;
                        }
                    }
                    ny += 36.0;
                    if *sec == SettingsSection::Account && app.settings_account_expanded {
                        for (si, (sub, ses, sen)) in [(AccountSub::Profile, "Perfil", "Profile"), (AccountSub::Billing, "Facturación", "Billing"), (AccountSub::Password, "Contraseña", "Password")].iter().enumerate() {
                            let srect = Rect::from_min_size(Pos2::new(nav_x + 22.0, ny), Vec2::new(214.0, 29.0));
                            let sresp = ui.interact(srect, ui.id().with(("crox_settings_acct_sub", si)), Sense::click());
                            let sactive = active && app.settings_account_sub == *sub;
                            if sactive {
                                painter.rect_filled(srect, 7.0, Color32::from_white_alpha(12));
                            } else if sresp.hovered() {
                                painter.rect_filled(srect, 7.0, Color32::from_white_alpha(7));
                            }
                            let sc = if sactive { WHITE } else { col([158, 164, 176]) };
                            painter.text(Pos2::new(srect.left() + 10.0, srect.center().y), Align2::LEFT_CENTER, tr(lang, ses, sen), fid(13.5, if sactive { FONT_BOLD } else { FONT_SEMI }), sc);
                            if sresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                app.settings_section = SettingsSection::Account;
                                app.settings_account_sub = *sub;
                            }
                            ny += 32.0;
                        }
                    }
                }

                let upd = Rect::from_min_size(Pos2::new(panel.left() + 30.0, panel.bottom() - 56.0), Vec2::new(158.0, 30.0));
                let upd_resp = ui.interact(upd, ui.id().with("crox_settings_update"), Sense::click());
                painter.rect_stroke(upd, 16.0, Stroke::new(1.0_f32, if upd_resp.hovered() { col([148, 156, 170]) } else { col([100, 108, 122]) }), StrokeKind::Inside);
                painter.text(upd.center(), Align2::CENTER_CENTER, tr(lang, "Buscar actualizaciones", "Check for updates"), fid(11.5, FONT_SEMI), col([224, 228, 235]));
                if upd_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    let channel = if app.state.settings.release_channel == "beta" { "Beta" } else { "Estable" };
                    let msg = format!("Crox {} (canal {}). Esta compilación no tiene actualizador remoto: consulta las versiones publicadas en github.com/Dreftian/Crox/releases.", env!("CARGO_PKG_VERSION"), channel);
                    app.notify(&msg, false);
                }
                painter.text(Pos2::new(upd.right() + 14.0, upd.center().y), Align2::LEFT_CENTER, format!("v{}", env!("CARGO_PKG_VERSION")), fid(11.0, FONT_SEMI), col([212, 216, 223]));

                let (_, es, en) = SECTIONS.iter().find(|(s, _, _)| *s == app.settings_section).copied().unwrap_or((SettingsSection::General, "General", "General"));
                let cx0 = panel.left() + 322.0;
                let cx1 = (cx0 + 710.0).min(panel.right() - 60.0);
                let (crumb, heading) = if app.settings_section == SettingsSection::Account {
                    let sub = match app.settings_account_sub {
                        AccountSub::Profile => tr(lang, "Perfil", "Profile"),
                        AccountSub::Billing => tr(lang, "Facturación", "Billing"),
                        AccountSub::Password => tr(lang, "Contraseña", "Password"),
                    };
                    (format!("{}  ›", tr(lang, "Mi cuenta", "My account")), sub)
                } else {
                    (format!("{}  ›", tr(lang, "Configuración", "Settings")), tr(lang, es, en))
                };
                painter.text(Pos2::new(cx0 + 2.0, panel.top() + 64.0), Align2::LEFT_TOP, crumb, fid(13.0, FONT_SEMI), col([170, 176, 187]));
                painter.text(Pos2::new(cx0, panel.top() + 86.0), Align2::LEFT_TOP, heading, fid(35.0, FONT_EXTRA), WHITE);
                scroll_rect = Rect::from_min_max(Pos2::new(cx0, panel.top() + 136.0), Pos2::new(cx1, panel.bottom() - 18.0));
            }

            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(scroll_rect).layout(egui::Layout::top_down(egui::Align::Min)));
            child.set_clip_rect(scroll_rect);
            egui::ScrollArea::vertical()
                .id_salt("crox_settings_scroll")
                .auto_shrink([false, false])
                .max_height(scroll_rect.height())
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(&mut child, |ui| {
                    ui.set_width(scroll_rect.width());
                    render_section(app, ui, &mut changed, lang);
                });
        });

    if requested_close {
        app.show_settings_overlay = false;
    }
    if changed {
        app.mark_dirty();
    }
}

fn render_section(app: &mut CroxApp, ui: &mut Ui, changed: &mut bool, lang: Language) {
    match app.settings_section {
        SettingsSection::General => general(app, ui, changed, lang),
        SettingsSection::Personalization => personalization(app, ui, changed, lang),
        SettingsSection::Highlights => highlights(app, ui, changed, lang),
        SettingsSection::Sessions => sessions(app, ui, changed, lang),
        SettingsSection::Accessibility => accessibility(app, ui, changed, lang),
        SettingsSection::Account => account(app, ui, changed, lang),
        SettingsSection::Notifications => notifications(app, ui, changed, lang),
    }
}

fn row(ui: &mut Ui, title: &str, desc: &str, height: f32, control: impl FnOnce(&mut Ui, Rect)) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter().clone();
    let draw_desc = |p: &egui::Painter, max_w: f32, start_y: f32, base: f32| {
        // Wand pinta las notas (p. ej. la advertencia de pines en el mapa) en ámbar.
        let mut y = start_y;
        for line in desc.split('\n') {
            if line.is_empty() {
                continue;
            }
            let warn = line.starts_with('⚠') || line.starts_with("Nota:");
            let color = if warn { col([238, 176, 58]) } else { MUTED };
            let size = if warn { base - 0.4 } else { base };
            let galley = p.layout(line.to_owned(), fid(size, FONT_UI), color, max_w);
            let h = galley.size().y;
            p.galley(Pos2::new(rect.left() + 4.0, y), galley, color);
            y += h + 2.0;
        }
    };
    if rect.width() < 560.0 {
        // Narrow sheet: reserve room for the right-hand control and let long labels
        // and descriptions wrap/ellipsize instead of sliding underneath it.
        let title_g = truncated_galley(&p, title, fid(14.2, FONT_SEMI), WHITE, (rect.width() - 118.0).max(150.0));
        p.galley(Pos2::new(rect.left() + 4.0, rect.top() + 12.0), title_g, WHITE);
        let desc_max = (rect.width() - 216.0).clamp(180.0, 280.0);
        draw_desc(&p, desc_max, rect.top() + 33.0, 11.0);
    } else {
        let mut tx = rect.left() + 4.0;
        let mut display_title = title;
        if let Some(rest) = title.strip_prefix("BETA · ") {
            let pill = Rect::from_min_size(Pos2::new(tx, rect.top() + 20.0), Vec2::new(38.0, 18.0));
            p.rect_filled(pill, 4.0, col([0, 199, 242]));
            p.text(pill.center(), Align2::CENTER_CENTER, "BETA", fid(9.6, FONT_EXTRA), Color32::from_rgb(10, 16, 22));
            tx += 45.0;
            display_title = rest;
        }
        p.text(Pos2::new(tx, rect.top() + 18.0), Align2::LEFT_TOP, display_title, fid(16.0, FONT_SEMI), WHITE);
        draw_desc(&p, (rect.width() * 0.62).max(280.0), rect.top() + 45.0, 12.2);
    }
    p.line_segment([Pos2::new(rect.left(), rect.bottom() - 0.5), Pos2::new(rect.right(), rect.bottom() - 0.5)], Stroke::new(1.0_f32, col(ROW_LINE)));
    control(ui, rect);
}

fn segmented(ui: &mut Ui, rect: Rect, id: &str, value: &mut bool, changed: &mut bool) {
    let resp = ui.interact(rect, ui.id().with(("crox_seg", id)), Sense::click());
    let p = ui.painter().clone();
    p.rect_filled(rect, 9.0, col([31, 37, 46]));
    let half = rect.width() * 0.5;
    let off = Rect::from_min_max(rect.min, Pos2::new(rect.left() + half, rect.bottom()));
    let on = Rect::from_min_max(Pos2::new(rect.left() + half, rect.top()), rect.max);
    if *value {
        p.rect_filled(on.shrink(2.0), 8.0, col([39, 205, 220]));
        p.text(on.center(), Align2::CENTER_CENTER, "On", fid(12.0, FONT_SEMI), Color32::WHITE);
        p.text(off.center(), Align2::CENTER_CENTER, "Off", fid(12.0, FONT_SEMI), col([145, 153, 166]));
    } else {
        p.rect_filled(off.shrink(2.0), 8.0, col([74, 82, 95]));
        p.text(off.center(), Align2::CENTER_CENTER, "Off", fid(12.0, FONT_SEMI), col([231, 234, 240]));
        p.text(on.center(), Align2::CENTER_CENTER, "On", fid(12.0, FONT_SEMI), col([145, 153, 166]));
    }
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        if let Some(pos) = ui.ctx().pointer_interact_pos() {
            let next = pos.x > rect.left() + half;
            if next != *value {
                *value = next;
                *changed = true;
            }
        }
    }
}

fn toggle_row(ui: &mut Ui, title: &str, desc: &str, height: f32, id: &str, value: &mut bool, changed: &mut bool) {
    row(ui, title, desc, height, |ui, rect| {
        let r = Rect::from_center_size(Pos2::new(rect.right() - 58.0, rect.center().y), Vec2::new(96.0, 32.0));
        segmented(ui, r, id, value, changed);
    });
}

fn button(ui: &mut Ui, rect: Rect, label: &str, primary: bool) -> bool {
    let resp = ui.interact(rect, ui.id().with(("crox_btn", label)), Sense::click());
    let p = ui.painter().clone();
    if primary {
        let bg = if resp.hovered() { col([237, 255, 92]) } else { col([231, 255, 12]) };
        p.rect_filled(rect, 16.0, bg);
        p.text(rect.center(), Align2::CENTER_CENTER, label, fid(12.2, FONT_SEMI), Color32::from_rgb(12, 14, 16));
    } else {
        let bg = if resp.hovered() { col([54, 61, 73]) } else { col([35, 41, 50]) };
        p.rect_filled(rect, 16.0, bg);
        p.rect_stroke(rect, 16.0, Stroke::new(1.0_f32, col([89, 97, 112])), StrokeKind::Inside);
        p.text(rect.center(), Align2::CENTER_CENTER, label, fid(12.2, FONT_SEMI), WHITE);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn icon_button(ui: &mut Ui, rect: Rect, label: &str) -> bool {
    let resp = ui.interact(rect, ui.id().with(("crox_icon_btn", label)), Sense::click());
    let p = ui.painter().clone();
    let bg = if resp.hovered() { col([54, 61, 73]) } else { col([35, 41, 50]) };
    p.rect_filled(rect, 16.0, bg);
    p.rect_stroke(rect, 16.0, Stroke::new(1.0_f32, col([89, 97, 112])), StrokeKind::Inside);
    paint_play(&p, Pos2::new(rect.left() + 18.0, rect.center().y), 9.0, WHITE);
    p.text(Pos2::new(rect.left() + 30.0, rect.center().y), Align2::LEFT_CENTER, label, fid(12.2, FONT_SEMI), WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Icono vectorial de nube (sin emoji) usado en Nube y almacenamiento / sesiones.
fn paint_cloud(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    p.circle_filled(Pos2::new(c.x - s * 0.28, c.y + s * 0.02), s * 0.24, color);
    p.circle_filled(Pos2::new(c.x + s * 0.02, c.y - s * 0.10), s * 0.31, color);
    p.circle_filled(Pos2::new(c.x + s * 0.30, c.y + s * 0.05), s * 0.20, color);
    p.rect_filled(Rect::from_min_max(Pos2::new(c.x - s * 0.34, c.y + s * 0.04), Pos2::new(c.x + s * 0.34, c.y + s * 0.26)), s * 0.1, color);
}

/// Icono vectorial de reproducción (triángulo) para el botón de probar sonido.
fn paint_play(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    p.add(egui::Shape::convex_polygon(
        vec![Pos2::new(c.x - s * 0.32, c.y - s * 0.42), Pos2::new(c.x + s * 0.46, c.y), Pos2::new(c.x - s * 0.32, c.y + s * 0.42)],
        color,
        Stroke::NONE,
    ));
}

fn link_line(ui: &mut Ui, label: &str, accent: Color32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
    let p = ui.painter().clone();
    let color = if resp.hovered() { col([140, 228, 255]) } else { accent };
    let pos = Pos2::new(rect.left() + 4.0, rect.top() + 4.0);
    let galley = p.layout(label.to_owned(), fid(12.2, FONT_SEMI), color, rect.width());
    let w = galley.size().x;
    p.galley(pos, galley, color);
    p.line_segment([Pos2::new(pos.x, pos.y + 16.0), Pos2::new(pos.x + w, pos.y + 16.0)], Stroke::new(1.0_f32, color));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn stepper(ui: &mut Ui, rect: Rect, id: &str, value: &mut u32, min: u32, max: u32, step: u32, suffix: &str, changed: &mut bool) {
    let p = ui.painter().clone();
    let minus = Rect::from_center_size(Pos2::new(rect.right() - 136.0, rect.center().y), Vec2::new(28.0, 28.0));
    let plus = Rect::from_center_size(Pos2::new(rect.right() - 28.0, rect.center().y), Vec2::new(28.0, 28.0));
    let minus_resp = ui.interact(minus, ui.id().with(("crox_step_m", id)), Sense::click());
    let plus_resp = ui.interact(plus, ui.id().with(("crox_step_p", id)), Sense::click());
    p.rect_filled(minus, 8.0, if minus_resp.hovered() { col([55, 63, 75]) } else { col([34, 40, 49]) });
    p.rect_filled(plus, 8.0, if plus_resp.hovered() { col([55, 63, 75]) } else { col([34, 40, 49]) });
    p.text(minus.center(), Align2::CENTER_CENTER, "−", fid(17.0, FONT_SEMI), WHITE);
    p.text(plus.center(), Align2::CENTER_CENTER, "+", fid(16.0, FONT_SEMI), WHITE);
    p.text(Pos2::new(rect.right() - 82.0, rect.center().y), Align2::CENTER_CENTER, format!("{value} {suffix}"), fid(13.0, FONT_SEMI), WHITE);
    if minus_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        *value = value.saturating_sub(step).max(min);
        *changed = true;
    }
    if plus_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        *value = (*value + step).min(max);
        *changed = true;
    }
}

fn combo(ui: &mut Ui, rect: Rect, id: &str, current: &str, options: &[(usize, String)]) -> Option<usize> {
    let mut selected = None;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    egui::ComboBox::from_id_salt(("crox_combo", id))
        .width(rect.width() - 8.0)
        .selected_text(RichText::new(current).color(WHITE).size(13.0))
        .show_ui(&mut child, |ui| {
            for (val, label) in options {
                if ui.selectable_label(false, label).clicked() {
                    selected = Some(*val);
                }
            }
        });
    selected
}

fn section_title(ui: &mut Ui, title: &str, subtitle: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 68.0), Sense::hover());
    let p = ui.painter().clone();
    p.text(Pos2::new(rect.left() + 4.0, rect.top() + 2.0), Align2::LEFT_TOP, title, fid(19.0, FONT_BOLD), WHITE);
    p.text(Pos2::new(rect.left() + 4.0, rect.top() + 34.0), Align2::LEFT_TOP, subtitle, fid(12.2, FONT_UI), MUTED);
    p.line_segment([Pos2::new(rect.left(), rect.bottom() - 0.5), Pos2::new(rect.right(), rect.bottom() - 0.5)], Stroke::new(1.0_f32, col(ROW_LINE)));
}

fn radio_line(ui: &mut Ui, rect: Rect, id: &str, selected: bool, label: &str) -> bool {
    let resp = ui.interact(rect, ui.id().with(("crox_radio", id)), Sense::click());
    let p = ui.painter().clone();
    let c = Pos2::new(rect.left() + 8.0, rect.center().y);
    let ring = if selected { col([48, 194, 224]) } else { col([92, 99, 110]) };
    p.circle_stroke(c, 5.6, Stroke::new(1.4_f32, ring));
    if selected { p.circle_filled(c, 3.1, col([48, 194, 224])); }
    p.text(Pos2::new(rect.left() + 23.0, rect.center().y), Align2::LEFT_CENTER, label, fid(12.6, FONT_SEMI), WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn choice_chip(ui: &mut Ui, rect: Rect, id: &str, selected: bool, label: &str) -> bool {
    let resp = ui.interact(rect, ui.id().with(("crox_chip", id)), Sense::click());
    let p = ui.painter().clone();
    let bg = if selected { col([32, 84, 98]) } else if resp.hovered() { col([51, 58, 70]) } else { col([36, 42, 51]) };
    let border = if selected { col([56, 198, 226]) } else { col([68, 76, 90]) };
    p.rect_filled(rect, 7.0, bg);
    p.rect_stroke(rect, 7.0, Stroke::new(1.0_f32, border), StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, label, fid(12.3, FONT_SEMI), if selected { WHITE } else { col([196, 202, 212]) });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn slider_row(ui: &mut Ui, rect: Rect, id: &str, value: &mut f32, min: f32, max: f32, suffix: &str, decimals: usize, changed: &mut bool) {
    let p = ui.painter().clone();
    let cy = rect.center().y;
    let boxr = Rect::from_center_size(Pos2::new(rect.right() - 224.0, cy), Vec2::new(64.0, 28.0));
    p.rect_filled(boxr, 6.0, col([32, 38, 47]));
    p.text(boxr.center(), Align2::CENTER_CENTER, format!("{:.*}{}", decimals, *value, suffix), fid(12.0, FONT_SEMI), col([214, 219, 227]));
    let track = Rect::from_min_max(Pos2::new(rect.right() - 176.0, cy - 3.0), Pos2::new(rect.right() - 12.0, cy + 3.0));
    let hit = Rect::from_center_size(track.center(), Vec2::new(track.width() + 8.0, 28.0));
    let resp = ui.interact(hit, ui.id().with(("crox_slider", id)), Sense::click_and_drag());
    let t = ((*value - min) / (max - min).max(0.001)).clamp(0.0, 1.0);
    p.rect_filled(track, 3.0, col([62, 68, 79]));
    let fill = Rect::from_min_max(track.min, Pos2::new(track.left() + track.width() * t, track.bottom()));
    p.rect_filled(fill, 3.0, col([36, 182, 214]));
    p.circle_filled(Pos2::new(track.left() + track.width() * t, cy), 8.0, Color32::WHITE);
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = ui.ctx().pointer_interact_pos() {
            let nt = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
            *value = min + (max - min) * nt;
            *changed = true;
        }
    }
}

fn general(app: &mut CroxApp, ui: &mut Ui, changed: &mut bool, lang: Language) {
    let close_before = app.state.settings.close_behavior;
    let mut close_tray = close_before == CloseBehavior::MinimizeToTray;
    toggle_row(ui, tr(lang, "Minimizar al cerrar", "Minimize on close"), tr(lang, "Al cerrar la ventana, Crox sigue activo y se minimiza a la barra de tareas (esta build no crea icono de bandeja).", "Closing the window keeps Crox running and minimizes it to the taskbar (this build does not create a tray icon)."), 92.0, "close_tray", &mut close_tray, changed);
    if close_tray != (close_before == CloseBehavior::MinimizeToTray) {
        app.state.settings.close_behavior = if close_tray { CloseBehavior::MinimizeToTray } else { CloseBehavior::Quit };
    }
    let s = &mut app.state.settings;
    toggle_row(ui, tr(lang, "Iniciar Crox al iniciar sesión", "Launch Crox at sign-in"), tr(lang, "Registra Crox en el inicio de Windows para tu usuario (HKCU Run).", "Registers Crox in Windows startup for your user (HKCU Run)."), 92.0, "auto_start", &mut s.auto_start, changed);
    toggle_row(ui, tr(lang, "Iniciar minimizado al arrancar con Windows", "Start minimized on automatic launch"), tr(lang, "El inicio automático añade --minimized y Crox arranca en la barra de tareas.", "Automatic startup adds --minimized so Crox starts minimized to the taskbar."), 92.0, "start_min", &mut s.start_minimized, changed);

    row(ui, tr(lang, "Idioma", "Language"), tr(lang, "Cambia el idioma de la aplicación.", "Change the application language."), 86.0, |ui, rect| {
        let narrow = rect.width() < 560.0;
        let cur = if app.state.settings.language_auto { "Automático (español)" } else if lang == Language::Es { "Español" } else { "English" };
        let opts = vec![(0usize, "Automático (español)".to_string()), (1, "Español".to_string()), (2, "English".to_string())];
        let r = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y + 8.0), Vec2::new(168.0, 28.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 132.0, rect.center().y), Vec2::new(230.0, 32.0)) };
        if let Some(v) = combo(ui, r, "language", cur, &opts) {
            app.state.settings.language_auto = v == 0;
            app.state.settings.language = if v == 2 { Language::En } else { Language::Es };
            *changed = true;
        }
    });
    row(ui, tr(lang, "Canal de lanzamientos", "Release channel"), tr(lang, "Preferencia local informativa: esta build no descarga canales Beta ni actualizaciones automáticas.", "Local informational preference: this build does not download Beta channels or automatic updates."), 86.0, |ui, rect| {
        let narrow = rect.width() < 560.0;
        let cur = if app.state.settings.release_channel == "beta" { "Beta" } else { "Estable" };
        let opts = vec![(0usize, "Estable".to_string()), (1, "Beta".to_string())];
        let r = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y + 8.0), Vec2::new(168.0, 28.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 132.0, rect.center().y), Vec2::new(230.0, 32.0)) };
        if let Some(v) = combo(ui, r, "channel", cur, &opts) {
            app.state.settings.release_channel = if v == 1 { "beta".into() } else { "stable".into() };
            *changed = true;
        }
    });
    let s = &mut app.state.settings;
    let narrow_general = ui.available_width() < 560.0;
    let discord_es = "Preferencia local guardada en tu perfil. Esta build no se conecta a Discord Rich Presence ni publica tu actividad.";
    let discord_en = "Local preference saved in your profile. This build does not connect to Discord Rich Presence or publish your activity.";
    toggle_row(ui, tr(lang, "Compartir actividad de juego en Discord", "Share game activity on Discord"), tr(lang, discord_es, discord_en), if narrow_general { 98.0 } else { 108.0 }, "discord", &mut s.discord_presence, changed);

    row(ui, tr(lang, "Configuración de privacidad", "Privacy settings"), tr(lang, "Gestiona tu configuración de privacidad y ejerce tus derechos de privacidad, incluyendo exclusiones. Todos tus datos se guardan solo en este equipo.", "Manage your privacy settings and exercise your privacy rights, including opt-outs. All your data stays on this computer."), 96.0, |ui, rect| {
        let narrow = rect.width() < 560.0;
        let b = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y + 8.0), Vec2::new(168.0, 30.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 142.0, rect.center().y), Vec2::new(264.0, 34.0)) };
        let label = if narrow { tr(lang, "Abrir privacidad ↗", "Open privacy ↗") } else { tr(lang, "Abrir configuración de privacidad ↗", "Open privacy settings ↗") };
        if button(ui, b, label, false) {
            let display = app.config_path_display();
            if let Some(dir) = std::path::Path::new(&display).parent() {
                let _ = crox_process::open_folder(&dir.to_string_lossy(), true);
            }
            app.notify(tr(lang, "Los datos de Crox son locales: se abrió la carpeta de configuración.", "Crox data is local: the configuration folder was opened."), false);
        }
    });
    row(ui, tr(lang, "Guardar registro", "Save log"), tr(lang, "Guarda un registro de diagnóstico para soporte técnico.", "Save a diagnostic log for technical support."), 92.0, |ui, rect| {
        let b = Rect::from_center_size(Pos2::new(rect.right() - 84.0, rect.center().y), Vec2::new(148.0, 34.0));
        if button(ui, b, tr(lang, "Guardar registro…", "Save log…"), false) {
            let mut log = String::new();
            let _ = writeln!(log, "Crox {} diagnostic log", env!("CARGO_PKG_VERSION"));
            let _ = writeln!(log, "Generated: {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
            let _ = writeln!(log, "Games: {} (Steam+Epic+custom)", app.state.games.len());
            let _ = writeln!(log, "Theme: {:?}; language: {:?}; channel: {}", app.state.settings.theme, app.state.settings.language, app.state.settings.release_channel);
            let _ = writeln!(log, "Auto start: {}; start minimized: {}; close behavior: {:?}", app.state.settings.auto_start, app.state.settings.start_minimized, app.state.settings.close_behavior);
            let _ = writeln!(log, "State file: {}", app.config_path_display());
            let folder = std::path::PathBuf::from(&app.state.settings.capture_folder);
            let _ = std::fs::create_dir_all(&folder);
            let file = folder.join("crox-diagnostico.log");
            match std::fs::write(&file, log) {
                Ok(_) => app.notify(&format!("Registro guardado en {}", file.display()), false),
                Err(e) => app.notify(&format!("No se pudo guardar el registro: {e}"), true),
            }
        }
    });
    row(ui, tr(lang, "Diagnóstico de entorno", "Environment diagnostics"), tr(lang, "Comprueba loopback 127.0.0.1, filtros tipo AdGuard, antivirus, tiendas y estado del motor real.", "Checks 127.0.0.1 loopback, AdGuard-like filters, antivirus, storefronts, and live engine status."), 92.0, |ui, rect| {
        let b = Rect::from_center_size(Pos2::new(rect.right() - 94.0, rect.center().y), Vec2::new(168.0, 34.0));
        if button(ui, b, tr(lang, "Abrir diagnóstico…", "Open diagnostics…"), false) {
            app.show_diagnostics_modal = true;
        }
    });
    ui.add_space(4.0);
    if link_line(ui, tr(lang, "¿Necesitas ayuda? Consulta la guía de configuración ↗", "Need help? Read the settings guide ↗"), col([62, 198, 232])) {
        app.notify(tr(lang, "Guía local: tus preferencias se guardan en state.json dentro de la carpeta de configuración de Crox.", "Local guide: your preferences are stored in state.json inside Crox's configuration folder."), false);
    }
}

fn personalization(app: &mut CroxApp, ui: &mut Ui, changed: &mut bool, lang: Language) {
    {
        let before = app.state.settings.hotkeys_enabled;
        let mut disabled = !before;
        toggle_row(ui, tr(lang, "Desactivar atajos de teclado", "Disable keyboard hotkeys"), tr(lang, "Desactiva la opción de controlar los mods con los atajos de teclado.", "Disables controlling mods with keyboard shortcuts."), 80.0, "hotkeys_disabled", &mut disabled, changed);
        if disabled == before { app.state.settings.hotkeys_enabled = !disabled; *changed = true; }
    }
    {
        let s = &mut app.state.settings;
        toggle_row(ui, tr(lang, "BETA · Habilitar nueva superposición de Crox", "BETA · Enable new Crox overlay"), tr(lang, "Habilita la nueva superposición del juego para acceder a mods y otras funciones mientras juegas.", "Enables the new in-game overlay for mods and other features while playing."), 88.0, "new_overlay", &mut s.new_overlay_enabled, changed);
        let narrow = ui.available_width() < 560.0;
        let alt_title_es = if narrow { "BETA · Atajo alternativo" } else { "BETA · Usar tecla de acceso rápido alternativa para la superposición" };
        let alt_title_en = if narrow { "BETA · Alternate shortcut" } else { "BETA · Use alternate overlay hotkey" };
        let alt_desc_es = if narrow { "Elige la tecla rápida para abrir la superposición del juego." } else { "Selecciona la tecla de acceso rápido usada para activar la superposición del juego." };
        let alt_desc_en = if narrow { "Choose the quick key that opens the in-game overlay." } else { "Select the shortcut used to open the in-game overlay." };
        row(ui, tr(lang, alt_title_es, alt_title_en), tr(lang, alt_desc_es, alt_desc_en), 78.0, |ui, rect| {
            for (i, (val, label)) in [(false, "Alt+W"), (true, "Alt+`")].iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(rect.right() - 168.0, rect.top() + 12.0 + i as f32 * 26.0), Vec2::new(168.0, 24.0));
                if radio_line(ui, r, if *val { "alt_hotkey_b" } else { "alt_hotkey_a" }, s.overlay_hotkey_alt == *val, label) && s.overlay_hotkey_alt != *val {
                    s.overlay_hotkey_alt = *val; *changed = true;
                }
            }
        });
    }
    {
        let s = &mut app.state.settings;
        toggle_row(ui, tr(lang, "Desactivar entrada de voz", "Disable voice input"), tr(lang, "Desactiva la activación de entrada de voz mediante la tecla de acceso rápido del Asistente de juego.", "Disables the voice-input hotkey for the game assistant."), 82.0, "voice_disabled", &mut s.voice_disabled, changed);
    }
    row(ui, tr(lang, "Tecla de acceso rápido de voz", "Voice shortcut"), tr(lang, "Selecciona la tecla de acceso rápido utilizada para activar la entrada de voz del Asistente de juego (editable).", "Select the hotkey used to activate assistant voice input (editable)."), 94.0, |ui, rect| {
        let pill = Rect::from_center_size(Pos2::new(rect.right() - 72.0, rect.top() + 38.0), Vec2::new(136.0, 30.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(pill).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let resp = child.add(egui::TextEdit::singleline(&mut app.state.settings.voice_hotkey).font(fid(12.0, FONT_SEMI)).margin(Margin::symmetric(10, 6)).desired_width(pill.width()));
        if resp.changed() { *changed = true; }
        resp.on_hover_text(tr(lang, "Escribe la combinación de teclas para la entrada de voz.", "Type the key combination for voice input."));
    });
    {
        let before = app.state.settings.game_guide_enabled;
        let mut disabled = !before;
        toggle_row(ui, tr(lang, "Desactivar la Guía del juego", "Disable game guide"), tr(lang, "Oculta las sugerencias de la guía del juego con IA.", "Hide AI game-guide suggestions."), 80.0, "guide_disabled", &mut disabled, changed);
        if disabled == before { app.state.settings.game_guide_enabled = !disabled; *changed = true; }
    }
    {
        let before = app.state.settings.maps_enabled;
        let mut disabled = !before;
        toggle_row(ui, tr(lang, "Ocultar mapas interactivos", "Hide interactive maps"), tr(lang, "Oculta Mapas en la barra lateral y en la ficha de juego si solo usas mods.", "Hides Maps in the sidebar and game detail page if you only use mods."), 80.0, "maps_disabled", &mut disabled, changed);
        if disabled == before { app.state.settings.maps_enabled = !disabled; *changed = true; }
    }
    {
        let before = app.state.settings.auto_pin_mods;
        let mut disabled = !before;
        toggle_row(ui, tr(lang, "Desactivar mods anclados automáticamente", "Disable auto-pinned mods"), tr(lang, "Desactiva los mods anclados automáticamente en la página del juego.", "Disables mods pinned automatically on the game page."), 82.0, "pin_disabled", &mut disabled, changed);
        if disabled == before { app.state.settings.auto_pin_mods = !disabled; *changed = true; }
    }
    {
        let s = &mut app.state.settings;
        toggle_row(ui, tr(lang, "Sonidos de los mods", "Mod sounds"), tr(lang, "Reproduce sonidos al activar un mod.", "Play sounds when toggling a mod."), 82.0, "mod_sounds", &mut s.mod_sounds, changed);
    }
    {
        let mut vol = app.state.settings.mod_volume as f32;
        row(ui, tr(lang, "Volumen de los mods", "Mod volume"), tr(lang, "Cambia el volumen de los sonidos de los mods.", "Change the volume of mod toggle sounds."), 70.0, |ui, rect| {
            slider_row(ui, rect, "mod_volume", &mut vol, 0.0, 100.0, "", 0, changed);
        });
        let next_vol = vol.round().clamp(0.0, 100.0) as u8;
        if next_vol != app.state.settings.mod_volume { app.state.settings.mod_volume = next_vol; *changed = true; }
    }
    ui.add_space(10.0);
    section_title(ui, tr(lang, "Tema y apariencia", "Theme and appearance"), tr(lang, "Paleta visual, animaciones y respuesta sonora de la interfaz.", "Visual palette, animations and interface sound feedback."));
    row(ui, tr(lang, "Paquete de sonido", "Sound pack"), tr(lang, "Elige un paquete de sonido para activar los mods.", "Choose a sound pack for mod activations."), 90.0, |ui, rect| {
        let packs: Vec<(usize, String)> = SoundPack::ALL.iter().enumerate().map(|(i, sp)| (i, sp.label().to_string())).collect();
        let cur = app.state.settings.sound_pack.label();
        let narrow = rect.width() < 560.0;
        let r = if narrow {
            Rect::from_center_size(Pos2::new(rect.right() - 138.0, rect.center().y + 8.0), Vec2::new(168.0, 28.0))
        } else {
            Rect::from_center_size(Pos2::new(rect.right() - 196.0, rect.center().y), Vec2::new(254.0, 32.0))
        };
        if let Some(v) = combo(ui, r, "sound_pack", cur, &packs) {
            if let Some(sp) = SoundPack::ALL.get(v) {
                app.state.settings.sound_pack = *sp;
                *changed = true;
                app.cue(AudioCue::Enable);
            }
        }
        let test = if narrow {
            Rect::from_center_size(Pos2::new(rect.right() - 28.0, rect.center().y + 8.0), Vec2::new(56.0, 28.0))
        } else {
            Rect::from_center_size(Pos2::new(rect.right() - 50.0, rect.center().y), Vec2::new(92.0, 32.0))
        };
        if icon_button(ui, test, tr(lang, "Probar", "Test")) {
            app.cue(AudioCue::Execute);
        }
    });
    ui.add_space(10.0);
    section_title(ui, tr(lang, "Temas", "Themes"), tr(lang, "Cambia la apariencia de la aplicación.", "Change the appearance of the application."));
    {
        let cols = 4usize;
        let gap = 12.0_f32;
        let avail = ui.available_width();
        let card_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(96.0);
        let card_h = 92.0_f32;
        let rows = WandTheme::ALL.len().div_ceil(cols);
        let (area, _) = ui.allocate_exact_size(Vec2::new(avail, rows as f32 * (card_h + 8.0) + 6.0), Sense::hover());
        let painter = ui.painter().clone();
        for (i, theme) in WandTheme::ALL.iter().enumerate() {
            let tp = theme.palette();
            let col_i = i % cols;
            let row_i = i / cols;
            let r = Rect::from_min_size(
                Pos2::new(area.left() + col_i as f32 * (card_w + gap), area.top() + 4.0 + row_i as f32 * (card_h + 8.0)),
                Vec2::new(card_w, card_h),
            );
            let resp = ui.interact(r, ui.id().with(("crox_theme_card", i)), Sense::click());
            let active = app.state.settings.theme == *theme;
            let hovered = resp.hovered();
            let preview = Rect::from_min_size(r.min, Vec2::new(card_w, 62.0));
            painter.rect_filled(preview, 10.0, col(tp.surface));
            let inner = preview.shrink2(Vec2::new(10.0, 10.0));
            painter.rect_filled(inner, 6.0, col(tp.canvas));
            painter.rect_filled(Rect::from_min_size(Pos2::new(inner.left() + 6.0, inner.top() + 6.0), Vec2::new(inner.width() * 0.42, 6.0)), 3.0, col(tp.accent));
            painter.rect_filled(Rect::from_min_size(Pos2::new(inner.left() + 6.0, inner.top() + 17.0), Vec2::new(inner.width() * 0.62, 5.0)), 2.5, col(tp.text_muted));
            painter.rect_filled(Rect::from_min_size(Pos2::new(inner.left() + 6.0, inner.top() + 26.0), Vec2::new(inner.width() * 0.30, 5.0)), 2.5, col(tp.surface_alt));
            let stroke_col = if active { col(tp.accent) } else if hovered { col(tp.text_muted) } else { col(tp.border) };
            painter.rect_stroke(preview, 10.0, Stroke::new(if active { 2.0_f32 } else { 1.0_f32 }, stroke_col), StrokeKind::Inside);
            if active {
                let c = Pos2::new(preview.right() - 12.0, preview.top() + 12.0);
                painter.circle_filled(c, 7.0, col(tp.accent));
                painter.line_segment([c + Vec2::new(-3.2, 0.2), c + Vec2::new(-0.8, 2.8)], Stroke::new(1.6_f32, col(tp.accent_text)));
                painter.line_segment([c + Vec2::new(-0.8, 2.8), c + Vec2::new(3.4, -2.6)], Stroke::new(1.6_f32, col(tp.accent_text)));
            }
            painter.text(
                Pos2::new(r.left() + 4.0, preview.bottom() + 8.0),
                Align2::LEFT_TOP,
                tp.name,
                fid(12.5, if active { FONT_SEMI } else { FONT_UI }),
                if active { WHITE } else { col([176, 183, 195]) },
            );
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                app.state.settings.theme = *theme;
                *changed = true;
            }
        }
    }
    ui.add_space(6.0);
    let s = &mut app.state.settings;
    toggle_row(ui, tr(lang, "Efectos y animaciones", "Effects and animations"), tr(lang, "Transiciones suaves, resplandores al pasar el cursor y desplazamiento animado.", "Smooth transitions, hover glows and animated scrolling."), 86.0, "animations", &mut s.animations_enabled, changed);
    toggle_row(ui, tr(lang, "Sonido de la interfaz", "Interface sounds"), tr(lang, "Feedback sonoro Win32 al activar mods, guardar y navegar.", "Win32 audio feedback when toggling mods, saving and navigating."), 86.0, "sound", &mut s.sound_enabled, changed);
    let s = &mut app.state.settings;
    toggle_row(ui, tr(lang, "Guardar estado de mods", "Persist mod states"), tr(lang, "Recuerda los mods activados y sus valores entre sesiones.", "Remember enabled mods and their values between sessions."), 86.0, "save_mods", &mut s.save_mods_enabled, changed);
}

fn highlights(app: &mut CroxApp, ui: &mut Ui, changed: &mut bool, lang: Language) {
    const LINK: [u8; 3] = [62, 198, 232];
    ui.add_space(16.0);
    section_title(
        ui,
        tr(lang, "Momentos destacados instantáneos", "Instant highlights"),
        tr(lang, "Captura tus mejores momentos a demanda con un atajo de teclado.", "Capture your best moments on demand with a hotkey."),
    );
    {
        let s = &mut app.state.settings;
        toggle_row(
            ui,
            tr(lang, "Activar Momentos destacados instantáneos", "Enable instant highlights"),
            tr(lang, "Guarda tus momentos de juego con solo pulsar una tecla de acceso rápido.", "Save gameplay moments with a single hotkey press."),
            84.0,
            "auto_highlights",
            &mut s.auto_highlights_enabled,
            changed,
        );
    }
    if link_line(ui, tr(lang, "Más información", "Learn more"), col(LINK)) {
        app.notify(
            tr(lang, "Los Momentos destacados instantáneos guardan la grabación en tu carpeta de capturas local. La sincronización con la nube no está disponible en esta compilación.", "Instant highlights save the recording to your local captures folder. Cloud sync is not available in this build."),
            false,
        );
    }
    {
        // P0: la duración del destacado tiene su propio campo; el búfer usa clip_buffer_secs.
        let duration = &mut app.state.settings.clip_highlight_secs;
        row(ui, tr(lang, "Duración del destacado", "Highlight duration"), tr(lang, "Selecciona la duración de los momentos destacados del juego.", "Select the duration of captured game highlights."), 128.0, |ui, rect| {
            let options = [
                (15u32, tr(lang, "Últimos 15 segundos", "Last 15 seconds")),
                (30, tr(lang, "Últimos 30 segundos", "Last 30 seconds")),
                (60, tr(lang, "Último 1 minuto", "Last 1 minute")),
                (120, tr(lang, "Últimos 2 minutos", "Last 2 minutes")),
            ];
            for (i, (secs, label)) in options.iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(rect.right() - 204.0, rect.top() + 8.0 + i as f32 * 27.0), Vec2::new(204.0, 24.0));
                if radio_line(ui, r, &format!("dur_{secs}"), *duration == *secs, label) && *duration != *secs {
                    *duration = *secs;
                    *changed = true;
                }
            }
        });
    }
    row(ui, tr(lang, "Atajo de teclado para momento destacado instantáneo", "Instant highlight hotkey"), tr(lang, "Selecciona el atajo de teclado usado para capturar tus momentos destacados.", "Select the shortcut used to capture your highlights."), 82.0, |ui, rect| {
        let pill = Rect::from_center_size(Pos2::new(rect.right() - 60.0, rect.center().y), Vec2::new(84.0, 30.0));
        ui.painter().rect_filled(pill, 8.0, col([32, 38, 47]));
        ui.painter().text(pill.center(), Align2::CENTER_CENTER, "Ctrl \\", fid(12.0, FONT_SEMI), WHITE);
    });
    {
        let s = &mut app.state.settings;
        toggle_row(
            ui,
            tr(lang, "Activar pines destacados en el mapa", "Enable highlight pins on the map"),
            tr(lang, "Crea automáticamente pines en el mapa donde has capturado un momento destacado.\n⚠ Nota: Para ver tus clips en el mapa, debe haber una copia de seguridad de los vídeos en la nube. Solo compatible con juegos con Ubicación en directo y un mapa.", "Automatically pins highlights on the map.\n⚠ Note: To see your clips on the map, a cloud backup of the videos is required. Only supported for games with live location and a map."),
            124.0,
            "highlight_pins_on_map",
            &mut s.highlight_pins_on_map,
            changed,
        );
    }
    ui.add_space(14.0);
    section_title(
        ui,
        tr(lang, "Destacados automáticos", "Automatic highlights"),
        tr(lang, "Deja que Crox capture tus mejores momentos automáticamente.", "Let Crox capture your best moments automatically."),
    );
    {
        let s = &mut app.state.settings;
        toggle_row(
            ui,
            tr(lang, "Activar Destacados automáticos", "Enable automatic highlights"),
            tr(lang, "Crox detecta los momentos clave de tus partidas: eliminaciones, muertes, subidas de nivel y mucho más, y los guarda automáticamente como momentos destacados, sin necesidad de pulsar ninguna tecla de acceso rápido.\nNota: Puedes desactivar tipos de eventos específicos o gestionar Destacados automáticos juego por juego desde la página de cada juego.", "Crox detects key moments in your games: kills, deaths, level-ups and more, and saves them automatically as highlights without pressing any hotkey.\nNote: You can disable specific event types or manage automatic highlights per game from each game's page."),
            122.0,
            "auto_highlight_events",
            &mut s.auto_highlight_events,
            changed,
        );
    }
    {
        let s = &mut app.state.settings;
        toggle_row(
            ui,
            tr(lang, "Capturar audio bajo el clip", "Capture audio under the clip"),
            tr(lang, "Captura el audio desde el dispositivo de audio predeterminado e inclúyelo en los clips guardados.", "Capture audio from the default playback device and include it in saved clips."),
            86.0,
            "clip_audio",
            &mut s.auto_clip_audio,
            changed,
        );
    }
    let cfg_clip = &mut app.state.settings;
    row(ui, tr(lang, "Duración del búfer", "Buffer duration"), tr(lang, "Segundos de grabación temporal que se conservan antes de cada evento destacado.", "Seconds of rolling recording kept before each highlight event."), 84.0, |ui, rect| {
        stepper(ui, rect, "clip_buffer", &mut cfg_clip.clip_buffer_secs, 5, 120, 5, "s", changed);
    });
    ui.add_space(10.0);
    section_title(
        ui,
        tr(lang, "Configuración de captura", "Capture settings"),
        tr(lang, "Resolución, velocidad de fotogramas y fuentes de audio para cada momento destacado capturado.", "Resolution, frame rate and audio sources for each captured highlight."),
    );
    row(ui, tr(lang, "Calidad de vídeo", "Video quality"), tr(lang, "Selecciona la resolución y la tasa de fotogramas de los vídeos de juego grabados.", "Select the resolution and frame rate of recorded gameplay videos."), 84.0, |ui, rect| {
        let opts = vec![
            (0usize, "1080p a 60fps".to_string()),
            (1usize, "1080p a 30fps".to_string()),
            (2usize, "720p a 30fps".to_string()),
            (3usize, "360p a 24fps".to_string()),
        ];
        let cur = match app.state.settings.capture_quality.as_str() {
            "1080p30" => "1080p a 30fps",
            "720p30" => "720p a 30fps",
            "360p24" => "360p a 24fps",
            _ => "1080p a 60fps",
        };
        let r = Rect::from_center_size(Pos2::new(rect.right() - 120.0, rect.center().y), Vec2::new(210.0, 32.0));
        if let Some(v) = combo(ui, r, "capture_quality", cur, &opts) {
            app.state.settings.capture_quality = match v { 1 => "1080p30", 2 => "720p30", 3 => "360p24", _ => "1080p60" }.into();
            *changed = true;
        }
    });
    {
        let s = &mut app.state.settings;
        toggle_row(ui, tr(lang, "Micrófono", "Microphone"), tr(lang, "Captura la entrada de tu micrófono (preferencia local).", "Capture your microphone input (local preference)."), 80.0, "capture_mic", &mut s.capture_mic, changed);
    }
    ui.add_space(12.0);
    section_title(
        ui,
        tr(lang, "Nube y almacenamiento", "Cloud and storage"),
        tr(lang, "Dónde se guardan tus momentos destacados, cómo se sincronizan y qué conservar en este dispositivo.", "Where your highlights are stored, how they sync and what to keep on this device."),
    );
    {
        let s = &mut app.state.settings;
        toggle_row(
            ui,
            tr(lang, "Habilitar almacenamiento en la nube", "Enable cloud storage"),
            tr(lang, "Activa el almacenamiento en la nube para guardar tus momentos destacados. Esta compilación no tiene backend remoto: los clips se guardan solo en tu equipo.", "Enable cloud storage to keep your highlights online. This build has no remote backend: clips stay on your computer only."),
            98.0,
            "cloud_storage",
            &mut s.cloud_storage_enabled,
            changed,
        );
    }
    row(ui, tr(lang, "Cargas de momentos destacados", "Highlight uploads"), tr(lang, "Cargar al instante garantiza que los momentos destacados estén disponibles de inmediato. Cargar cuando se cierra el juego puede reducir el impacto en el rendimiento durante la partida. Desactivar el almacenamiento en la nube evitará que los momentos destacados se carguen.", "Uploading instantly makes highlights available right away. Uploading when the game closes can reduce the impact on performance while playing. Disabling cloud storage prevents highlights from uploading."), 122.0, |ui, rect| {
        let opts = [("instant", tr(lang, "Instantáneamente", "Instantly")), ("on_close", tr(lang, "Cuando se cierre el juego", "When the game closes")), ("never", tr(lang, "Nunca", "Never"))];
        for (i, (key, label)) in opts.iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(rect.right() - 196.0, rect.top() + 26.0 + i as f32 * 27.0), Vec2::new(196.0, 24.0));
            if radio_line(ui, r, &format!("upload_{key}"), app.state.settings.cloud_upload_mode == *key, label) && app.state.settings.cloud_upload_mode != *key {
                app.state.settings.cloud_upload_mode = (*key).into();
                *changed = true;
            }
        }
    });
    {
        let s = &mut app.state.settings;
        toggle_row(
            ui,
            tr(lang, "Conservar copias locales después de la carga", "Keep local copies after upload"),
            tr(lang, "Si la opción está desactivada, los momentos destacados se eliminan de tu ordenador tras cargarse correctamente en la nube. En esta build local nunca se eliminan archivos automáticamente.", "If disabled, highlights are removed from your computer after a successful upload. In this local build files are never removed automatically."),
            100.0,
            "keep_local",
            &mut s.keep_local_after_upload,
            changed,
        );
    }
    row(ui, tr(lang, "Eliminar datos de la nube", "Delete cloud data"), tr(lang, "Elimina tus datos de Momentos destacados de la nube.", "Delete your highlight data from the cloud."), 86.0, |ui, rect| {
        let b = Rect::from_center_size(Pos2::new(rect.right() - 108.0, rect.center().y), Vec2::new(196.0, 34.0));
        if button(ui, b, tr(lang, "Eliminar datos de la nube", "Delete cloud data"), false) {
            app.notify(tr(lang, "No hay datos en la nube: esta compilación guarda los momentos destacados solo en tu equipo.", "No cloud data: this build stores highlights on your computer only."), false);
        }
    });
    row(ui, tr(lang, "Exportar todos los vídeos", "Export all videos"), tr(lang, "Se descargarán todos los archivos de vídeo en tu directorio de Vídeos. Activa \"Conservar copias locales después de la carga\" para mantener los vídeos en tu dispositivo tras exportarlos.", "All video files will be downloaded to your Videos folder. Enable \"Keep local copies after upload\" to keep videos on your device after exporting."), 98.0, |ui, rect| {
        let b = Rect::from_center_size(Pos2::new(rect.right() - 108.0, rect.center().y), Vec2::new(196.0, 34.0));
        if button(ui, b, tr(lang, "Exportar todos los vídeos", "Export all videos"), false) {
            app.notify(tr(lang, "Exportación masiva no disponible en esta compilación local. Los clips ya están en tu carpeta de vídeos/capturas.", "Bulk export is not available in this local build. Clips already live in your videos/captures folder."), false);
        }
    });
    let folder = app.state.settings.capture_folder.clone();
    let folder_desc = format!("{} {} {}", tr(lang, "Elige dónde guardar los momentos destacados. Los vídeos se guardan en esta carpeta:", "Choose where to save your highlights. Videos are saved in this folder:"), folder, tr(lang, "(equivale a la carpeta de vídeos de Wand).", "(same as Wand's videos folder)."));
    row(ui, tr(lang, "Carpeta de vídeos", "Videos folder"), &folder_desc, 96.0, |ui, rect| {
        let change = Rect::from_center_size(Pos2::new(rect.right() - 266.0, rect.center().y), Vec2::new(212.0, 34.0));
        let open = Rect::from_center_size(Pos2::new(rect.right() - 74.0, rect.center().y), Vec2::new(136.0, 34.0));
        if button(ui, change, tr(lang, "Cambiar ubicación de carpeta", "Change folder location"), false) {
            let _ = crox_process::open_folder(&app.state.settings.capture_folder, true);
            app.notify(tr(lang, "Esta compilación no incluye selector de carpetas: se abrió la carpeta actual. Puedes cambiar capture_folder en state.json de Crox.", "This build has no folder picker: the current folder was opened. You can change capture_folder in Crox's state.json."), false);
        }
        if button(ui, open, tr(lang, "Abrir carpeta ↗", "Open folder ↗"), false) {
            let _ = crox_process::open_folder(&app.state.settings.capture_folder, true);
        }
    });
    ui.add_space(10.0);
    ui.label(RichText::new(tr(lang, "Los archivos .mp4/.mkv/.webm/.png/.jpg de esta carpeta aparecen en Mejores momentos y se pueden reproducir o eliminar desde Crox.", "Media files (.mp4/.mkv/.webm/.png/.jpg) in this folder appear under Highlights and can be played or removed from Crox.")).color(col([132, 140, 153])).size(11.5));
}

fn sessions(app: &mut CroxApp, ui: &mut Ui, changed: &mut bool, lang: Language) {
    ui.add_space(4.0);
    {
        // Icono vectorial de nube: deja claro que las sesiones son locales y no se sincronizan.
        let (strip, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::hover());
        let p = ui.painter().clone();
        paint_cloud(&p, Pos2::new(strip.left() + 16.0, strip.top() + 18.0), 15.0, col([132, 140, 153]));
        p.text(
            Pos2::new(strip.left() + 40.0, strip.top() + 18.0),
            Align2::LEFT_CENTER,
            tr(lang, "Las sesiones se guardan solo en este equipo; la copia en la nube no está disponible.", "Sessions are stored on this computer only; cloud backup is not available."),
            fid(12.0, FONT_UI),
            MUTED,
        );
        p.line_segment([Pos2::new(strip.left(), strip.bottom() - 0.5), Pos2::new(strip.right(), strip.bottom() - 0.5)], Stroke::new(1.0_f32, col(ROW_LINE)));
    }
    {
        let s = &mut app.state.settings;
        toggle_row(ui, tr(lang, "Procesar sesiones de juego", "Process game sessions"), tr(lang, "Recoge datos de partidas para mejorar tu experiencia de juego y habilitar características personalizadas. Si esta opción está desactivada, solo se registran marcas de tiempo básicas de la sesión.", "Collect gameplay data to improve your experience and enable personalized features. When disabled, only basic session timestamps are recorded."), 96.0, "session_hist", &mut s.session_history_enabled, changed);
    }
    let count = app.state.sessions.len();
    let retention = &mut app.state.settings.session_retention_days;
    row(ui, tr(lang, "Conservar historial", "Keep history for"), tr(lang, "Días que se conservan las sesiones antes de descartar las más antiguas.", "Days sessions are kept before older entries are discarded."), 82.0, |ui, rect| {
        stepper(ui, rect, "retention", retention, 7, 365, 7, tr(lang, "días", "days"), changed);
    });
    let desc = format!("{} {} · {}", count, tr(lang, "sesiones guardadas en este equipo.", "sessions stored on this computer."), tr(lang, "Datos locales, nunca se suben a la nube.", "Local data, never uploaded to the cloud."));
    row(ui, tr(lang, "Borrar historial de sesiones", "Clear session history"), &desc, 88.0, |ui, rect| {
        let b = Rect::from_center_size(Pos2::new(rect.right() - 88.0, rect.center().y), Vec2::new(156.0, 34.0));
        if button(ui, b, tr(lang, "Limpiar historial", "Clear history"), false) {
            app.state.sessions.clear();
            app.active_session = None;
            *changed = true;
            app.notify(tr(lang, "Historial de sesiones eliminado.", "Session history cleared."), false);
        }
    });
}

fn accessibility(app: &mut CroxApp, ui: &mut Ui, changed: &mut bool, lang: Language) {
    let narrow = ui.available_width() < 560.0;
    {
        let s = &mut app.state.settings;
        toggle_row(ui, tr(lang, "Usar el tema de contraste de Windows", "Use Windows contrast theme"), tr(lang, "Permite que Windows cambie los colores de la aplicación para mejorar el contraste.", "Lets Windows change application colors to improve contrast."), 82.0, "contrast", &mut s.high_contrast, changed);
        toggle_row(ui, tr(lang, "Punto de enfoque", "Focus point"), tr(lang, "Muestra un punto de referencia fijo en el centro de la pantalla para reducir el mareo por movimiento durante el juego.", "Shows a fixed reference dot in the center of the screen to reduce motion sickness while playing."), 90.0, "focus_dot", &mut s.focus_dot_enabled, changed);
    }
    row(ui, tr(lang, "Estilo", "Style"), tr(lang, "Aspecto del punto de enfoque superpuesto.", "Appearance of the overlay focus point."), if narrow { 112.0 } else { 68.0 }, |ui, rect| {
        let options = [(FocusDotStyle::Dot, tr(lang, "Punto", "Dot")), (FocusDotStyle::Crosshair, tr(lang, "Punto de mira", "Crosshair")), (FocusDotStyle::Grid, tr(lang, "Cuadrícula", "Grid"))];
        for (i, (style, label)) in options.iter().enumerate() {
            let r = if narrow {
                let w = (rect.width() - 20.0) / 3.0;
                Rect::from_min_size(Pos2::new(rect.left() + 4.0 + i as f32 * (w + 6.0), rect.top() + 72.0), Vec2::new(w, 32.0))
            } else {
                Rect::from_min_size(Pos2::new(rect.right() - 316.0 + i as f32 * 106.0, rect.top() + 19.0), Vec2::new(100.0, 32.0))
            };
            if choice_chip(ui, r, &format!("focus_style_{i}"), app.state.settings.focus_dot_style == *style, label) && app.state.settings.focus_dot_style != *style { app.state.settings.focus_dot_style = *style; *changed = true; }
        }
    });
    {
        let mut size = app.state.settings.focus_dot_size;
        let size_desc = if narrow { "" } else { tr(lang, "Diámetro en píxeles del punto de enfoque.", "Diameter in pixels of the focus point.") };
        row(ui, tr(lang, "Tamaño", "Size"), size_desc, 66.0, |ui, rect| {
            slider_row(ui, rect, "focus_size", &mut size, 4.0, 32.0, "", 0, changed);
        });
        if (size - app.state.settings.focus_dot_size).abs() > 0.01 { app.state.settings.focus_dot_size = size; *changed = true; }
    }
    row(ui, tr(lang, "Color", "Color"), tr(lang, "Color del punto de enfoque.", "Focus point color."), if narrow { 112.0 } else { 68.0 }, |ui, rect| {
        let options = [(FocusDotColor::Lime, tr(lang, "Verde claro", "Light green")), (FocusDotColor::White, tr(lang, "Blanco", "White")), (FocusDotColor::Yellow, tr(lang, "Amarillo", "Yellow"))];
        for (i, (fc, label)) in options.iter().enumerate() {
            let r = if narrow {
                let w = (rect.width() - 20.0) / 3.0;
                Rect::from_min_size(Pos2::new(rect.left() + 4.0 + i as f32 * (w + 6.0), rect.top() + 72.0), Vec2::new(w, 32.0))
            } else {
                Rect::from_min_size(Pos2::new(rect.right() - 322.0 + i as f32 * 108.0, rect.top() + 18.0), Vec2::new(102.0, 32.0))
            };
            if choice_chip(ui, r, &format!("focus_color_{i}"), app.state.settings.focus_dot_color == *fc, label) && app.state.settings.focus_dot_color != *fc { app.state.settings.focus_dot_color = *fc; *changed = true; }
        }
    });
    {
        let mut pct = app.state.settings.focus_dot_opacity * 100.0;
        let op_desc = if narrow { "" } else { tr(lang, "Transparencia del punto de enfoque sobre el juego.", "Focus point transparency over the game.") };
        row(ui, tr(lang, "Opacidad", "Opacity"), op_desc, 66.0, |ui, rect| {
            slider_row(ui, rect, "focus_opacity", &mut pct, 10.0, 100.0, " %", 0, changed);
        });
        if (pct / 100.0 - app.state.settings.focus_dot_opacity).abs() > 0.002 { app.state.settings.focus_dot_opacity = (pct / 100.0).clamp(0.1, 1.0); *changed = true; }
    }
    {
        let s = &mut app.state.settings;
        toggle_row(ui, tr(lang, "Reducir movimiento", "Reduce motion"), tr(lang, "Desactiva animaciones y transiciones no esenciales.", "Disable non-essential animations and transitions."), 80.0, "reduce_motion", &mut s.reduce_motion, changed);
        toggle_row(ui, tr(lang, "Texto grande (115 %)", "Larger text (115%)"), tr(lang, "Amplía toda la interfaz para facilitar la lectura.", "Scale the entire interface for easier reading."), 80.0, "large_text", &mut s.large_text, changed);
    }
    let hk = app.state.settings.overlay_hotkey.clone();
    row(ui, tr(lang, "Atajo del overlay", "Overlay hotkey"), tr(lang, "Pulsa este atajo para mostrar u ocultar el HUD flotante.", "Press this shortcut to show or hide the floating HUD."), 78.0, |ui, rect| {
        let pill = Rect::from_center_size(Pos2::new(rect.right() - 54.0, rect.center().y), Vec2::new(84.0, 30.0));
        ui.painter().rect_filled(pill, 8.0, col([35, 41, 50]));
        ui.painter().text(pill.center(), Align2::CENTER_CENTER, hk, fid(12.0, FONT_SEMI), WHITE);
    });
}

fn account(app: &mut CroxApp, ui: &mut Ui, changed: &mut bool, lang: Language) {
    match app.settings_account_sub {
        AccountSub::Billing => {
            let plan = if app.state.pro_demo_active { format!("Crox PRO Demo ({})", app.state.pro_plan) } else { tr(lang, "Crox Gratis (local)", "Crox Free (local)").to_string() };
            row(ui, tr(lang, "Plan actual", "Current plan"), &plan, 88.0, |ui, rect| {
                let b = Rect::from_center_size(Pos2::new(rect.right() - 92.0, rect.center().y), Vec2::new(164.0, 34.0));
                if button(ui, b, tr(lang, "Ver planes PRO", "View PRO plans"), true) {
                    app.show_settings_overlay = false;
                    app.show_pro_modal = true;
                }
            });
            row(ui, tr(lang, "Facturación y pagos", "Billing and payments"), tr(lang, "Crox es una build local sin cobros, tarjetas ni servidor de suscripciones.", "Crox is a local build with no charges, cards or subscription server."), 88.0, |_, _| {});
            return;
        }
        AccountSub::Password => {
            row(ui, tr(lang, "Seguridad local", "Local security"), tr(lang, "Crox no usa cuenta en la nube ni almacena contraseñas. Todo se guarda en state.json en este equipo.", "Crox uses no cloud account and stores no passwords. Everything lives in state.json on this computer."), 98.0, |ui, rect| {
                let b = Rect::from_center_size(Pos2::new(rect.right() - 92.0, rect.center().y), Vec2::new(164.0, 34.0));
                if button(ui, b, tr(lang, "Abrir carpeta", "Open folder"), false) {
                    let display = app.config_path_display();
                    if let Some(dir) = std::path::Path::new(&display).parent() {
                        let _ = crox_process::open_folder(&dir.to_string_lossy(), true);
                    }
                }
            });
            return;
        }
        AccountSub::Profile => {}
    }
    row(ui, tr(lang, "Nombre de perfil", "Profile name"), tr(lang, "Nombre visible en la barra superior y en los informes locales.", "Display name shown in the title bar and local reports."), 86.0, |ui, rect| {
        let narrow = rect.width() < 560.0;
        let r = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y + 8.0), Vec2::new(168.0, 30.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 150.0, rect.center().y), Vec2::new(284.0, 34.0)) };
        let resp = ui.put(r, egui::TextEdit::singleline(&mut app.state.settings.account_name).font(fid(13.5, FONT_UI)).margin(Margin::symmetric(10, 8)));
        if resp.changed() { *changed = true; }
    });
    row(ui, tr(lang, "Correo de contacto", "Contact email"), tr(lang, "Solo se usa para identificar tu perfil local; Crox no envía datos.", "Only used to identify your local profile; Crox sends no data."), 86.0, |ui, rect| {
        let narrow = rect.width() < 560.0;
        let r = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y + 8.0), Vec2::new(168.0, 30.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 150.0, rect.center().y), Vec2::new(284.0, 34.0)) };
        let resp = ui.put(r, egui::TextEdit::singleline(&mut app.state.settings.account_email).font(fid(13.5, FONT_UI)).margin(Margin::symmetric(10, 8)));
        if resp.changed() { *changed = true; }
    });
    let count = app.state.games.len();
    let desc = format!("{} {} · {}", count, tr(lang, "juegos sincronizados desde Steam y Epic Games.", "games synced from Steam and Epic Games."), tr(lang, "Plan: Asistencia Demo", "Plan: Demo assistance"));
    row(ui, tr(lang, "Conexiones de tiendas", "Store connections"), &desc, 94.0, |ui, rect| {
        let narrow = rect.width() < 560.0;
        let b = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y + 8.0), Vec2::new(168.0, 30.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 108.0, rect.center().y), Vec2::new(196.0, 34.0)) };
        let label = if narrow { tr(lang, "Conectar tiendas", "Connect stores") } else { tr(lang, "Conectar con Steam / Epic", "Connect Steam / Epic") };
        if button(ui, b, label, true) {
            app.rescan_steam();
        }
    });
    row(ui, tr(lang, "Datos locales", "Local data"), tr(lang, "Tu perfil y la biblioteca se guardan en %APPDATA%\\Crox\\state.json. No se sube nada a la nube.", "Your profile and library are stored in %APPDATA%\\Crox\\state.json. Nothing is uploaded."), 96.0, |ui, rect| {
        let narrow = rect.width() < 560.0;
        let b = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y + 8.0), Vec2::new(168.0, 30.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 88.0, rect.center().y), Vec2::new(156.0, 34.0)) };
        let label = if narrow { tr(lang, "Abrir datos", "Open data") } else { tr(lang, "Abrir carpeta de datos", "Open data folder") };
        if button(ui, b, label, false) {
            let display = app.config_path_display();
            if let Some(dir) = std::path::Path::new(&display).parent() {
                let _ = crox_process::open_folder(&dir.to_string_lossy(), true);
            }
        }
    });
}

fn notifications(app: &mut CroxApp, ui: &mut Ui, changed: &mut bool, lang: Language) {
    let s = &mut app.state.settings;
    toggle_row(
        ui,
        tr(lang, "Notificaciones en el escritorio", "Desktop notifications"),
        tr(lang, "Activa las notificaciones en el escritorio para las actualizaciones de los juegos que sigues, los juegos recién instalados y los juegos iniciados fuera de Crox.", "Enable desktop notifications for updates to games you follow, newly installed games and games launched outside Crox."),
        98.0,
        "notif_all",
        &mut s.notifications_enabled,
        changed,
    );
    toggle_row(ui, tr(lang, "Avisos de inicio de juego", "Game launch prompts"), tr(lang, "Te ofrece mods cuando inicias un juego compatible fuera de Crox.", "Offers mods when you launch a supported game outside Crox."), 86.0, "notif_launch", &mut s.notify_game_launch, changed);
    toggle_row(ui, tr(lang, "Alertas de juegos nuevos", "New game alerts"), tr(lang, "Avísame cuando un juego que instale funcione con Crox.", "Notify me when a game I install works with Crox."), 86.0, "notif_new", &mut s.notify_new_games, changed);
    toggle_row(ui, tr(lang, "Actualizaciones de juegos y biblioteca", "Game and library updates"), tr(lang, "Avisa cuando un juego instalado cambia de versión o se añade a la biblioteca.", "Notify when an installed game changes version or is added to the library."), 92.0, "notif_upd", &mut s.notify_updates, changed);
    toggle_row(ui, tr(lang, "Momentos destacados y capturas", "Highlights and captures"), tr(lang, "Avisa cuando se guarda un clip o un momento destacado nuevo.", "Notify when a new clip or highlight is saved."), 92.0, "notif_hl", &mut s.notify_highlights, changed);
    toggle_row(ui, tr(lang, "Sonido de notificación", "Notification sound"), tr(lang, "Reproduce un aviso sonoro al mostrar una notificación.", "Play a sound cue when a notification is shown."), 86.0, "notif_snd", &mut s.notify_sound, changed);
    // "Juegos que sigues" en una sola línea: título a la izquierda y lista/estado en la misma fila.
    {
        let followed: Vec<String> = app.state.games.iter().filter(|g| g.followed).map(|g| g.title.clone()).collect();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover());
        let p = ui.painter().clone();
        p.text(Pos2::new(rect.left() + 4.0, rect.center().y), Align2::LEFT_CENTER, tr(lang, "Juegos que sigues", "Games you follow"), fid(16.0, FONT_SEMI), WHITE);
        let (text, color) = if followed.is_empty() {
            (tr(lang, "No sigues ningún juego.", "You are not following any games.").to_string(), MUTED)
        } else {
            (followed.join(", "), col([196, 202, 212]))
        };
        let title_w = p.layout_no_wrap(tr(lang, "Juegos que sigues", "Games you follow").to_string(), fid(16.0, FONT_SEMI), WHITE).size().x;
        let max_w = (rect.width() - title_w - 40.0).max(120.0);
        let galley = truncated_galley(&p, &text, fid(12.6, FONT_UI), color, max_w);
        let gx = (rect.right() - 4.0 - galley.size().x).max(rect.left() + 4.0 + title_w + 12.0);
        p.galley(Pos2::new(gx, rect.center().y - galley.size().y * 0.5), galley, color);
        p.line_segment([Pos2::new(rect.left(), rect.bottom() - 0.5), Pos2::new(rect.right(), rect.bottom() - 0.5)], Stroke::new(1.0_f32, col(ROW_LINE)));
    }
    row(ui, tr(lang, "Probar notificación", "Test notification"), tr(lang, "Muestra un aviso de ejemplo en la esquina inferior derecha.", "Show a sample notification in the bottom-right corner."), 86.0, |ui, rect| {
        let narrow = rect.width() < 560.0;
        let b = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y + 8.0), Vec2::new(168.0, 30.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 104.0, rect.center().y), Vec2::new(188.0, 34.0)) };
        let label = if narrow { tr(lang, "Enviar aviso", "Send test") } else { tr(lang, "Enviar notificación", "Send notification") };
        if button(ui, b, label, true) {
            app.notify(tr(lang, "Notificación de prueba de Crox", "Crox test notification"), false);
            if app.state.settings.notify_sound { app.cue(AudioCue::Enable); }
        }
    });
}
