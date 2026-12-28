use std::fmt::Write as _;

use crox_core::i18n::tr;
use crox_core::model::{CloseBehavior, FocusDotColor, FocusDotStyle, Language, SoundPack};
use crox_core::WandTheme;
use crox_process::AudioCue;
use egui::{Align2, Color32, CornerRadius, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::{CroxApp, SettingsSection};
use crate::ui::{col, fid, truncated_galley, FONT_BOLD, FONT_EXTRA, FONT_SEMI, FONT_UI};

const WHITE: Color32 = Color32::from_rgb(242, 244, 247);
const MUTED: Color32 = Color32::from_rgb(154, 161, 172);
const ROW_LINE: [u8; 3] = [36, 42, 51];
const PANEL: [u8; 3] = [18, 21, 27];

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
                painter.line_segment([Pos2::new(sep_x, panel.top()), Pos2::new(sep_x, panel.bottom())], Stroke::new(1.0_f32, col([28, 32, 39])));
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
                let nav_y = panel.top() + 68.0;
                for (i, (sec, es, en)) in SECTIONS.iter().enumerate() {
                    let rect = Rect::from_min_size(Pos2::new(nav_x, nav_y + i as f32 * 36.0), Vec2::new(236.0, 30.0));
                    let resp = ui.interact(rect, ui.id().with(("crox_settings_nav", i)), Sense::click());
                    let active = app.settings_section == *sec;
                    if resp.hovered() && !active {
                        painter.rect_filled(rect, 8.0, Color32::from_white_alpha(7));
                    }
                    let label = if *sec == SettingsSection::Account {
                        format!("›  {}", tr(lang, es, en))
                    } else {
                        tr(lang, es, en).to_string()
                    };
                    let color = if active { WHITE } else if resp.hovered() { col([214, 219, 227]) } else { col([166, 172, 183]) };
                    painter.text(Pos2::new(rect.left(), rect.center().y), Align2::LEFT_CENTER, label, fid(15.0, if active { FONT_BOLD } else { FONT_SEMI }), color);
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        app.settings_section = *sec;
                    }
                }

                let upd = Rect::from_min_size(Pos2::new(panel.left() + 30.0, panel.bottom() - 56.0), Vec2::new(158.0, 30.0));
                let upd_resp = ui.interact(upd, ui.id().with("crox_settings_update"), Sense::click());
                painter.rect_stroke(upd, 16.0, Stroke::new(1.0_f32, if upd_resp.hovered() { col([148, 156, 170]) } else { col([100, 108, 122]) }), StrokeKind::Inside);
                painter.text(upd.center(), Align2::CENTER_CENTER, tr(lang, "Buscar actualizaciones", "Check for updates"), fid(11.5, FONT_SEMI), col([224, 228, 235]));
                if upd_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    let channel = if app.state.settings.release_channel == "beta" { "Beta" } else { "Estable" };
                    let msg = format!("Crox {} · canal {} · ya tienes la última versión.", env!("CARGO_PKG_VERSION"), channel);
                    app.notify(&msg, false);
                }
                painter.text(Pos2::new(upd.right() + 14.0, upd.center().y), Align2::LEFT_CENTER, format!("v{}", env!("CARGO_PKG_VERSION")), fid(11.0, FONT_SEMI), col([212, 216, 223]));

                let (_, es, en) = SECTIONS.iter().find(|(s, _, _)| *s == app.settings_section).copied().unwrap_or((SettingsSection::General, "General", "General"));
                let cx0 = panel.left() + 322.0;
                let cx1 = (cx0 + 710.0).min(panel.right() - 60.0);
                painter.text(Pos2::new(cx0 + 2.0, panel.top() + 64.0), Align2::LEFT_TOP, format!("{}  ›", tr(lang, "Configuración", "Settings")), fid(13.0, FONT_SEMI), col([170, 176, 187]));
                painter.text(Pos2::new(cx0, panel.top() + 86.0), Align2::LEFT_TOP, tr(lang, es, en), fid(35.0, FONT_EXTRA), WHITE);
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
    if rect.width() < 560.0 {
        // Narrow sheet: reserve room for the right-hand control and let long labels
        // and descriptions wrap/ellipsize instead of sliding underneath it.
        let title_g = truncated_galley(&p, title, fid(14.2, FONT_SEMI), WHITE, (rect.width() - 118.0).max(150.0));
        p.galley(Pos2::new(rect.left() + 4.0, rect.top() + 12.0), title_g, WHITE);
        let desc_max = (rect.width() - 216.0).clamp(180.0, 280.0);
        let galley = p.layout(desc.to_owned(), fid(11.0, FONT_UI), MUTED, desc_max);
        p.galley(Pos2::new(rect.left() + 4.0, rect.top() + 33.0), galley, MUTED);
    } else {
        p.text(Pos2::new(rect.left() + 4.0, rect.top() + 18.0), Align2::LEFT_TOP, title, fid(16.0, FONT_SEMI), WHITE);
        let galley = p.layout(desc.to_owned(), fid(12.2, FONT_UI), MUTED, (rect.width() * 0.62).max(280.0));
        p.galley(Pos2::new(rect.left() + 4.0, rect.top() + 45.0), galley, MUTED);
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
    toggle_row(ui, tr(lang, "Cerrar en la bandeja", "Close to tray"), tr(lang, "Haz que Crox se minimice a la bandeja del sistema cuando cierres la aplicación.", "Make Crox minimize to the system tray when you close the application."), 92.0, "close_tray", &mut close_tray, changed);
    if close_tray != (close_before == CloseBehavior::MinimizeToTray) {
        app.state.settings.close_behavior = if close_tray { CloseBehavior::MinimizeToTray } else { CloseBehavior::Quit };
    }
    let s = &mut app.state.settings;
    toggle_row(ui, tr(lang, "Iniciar Crox al iniciar sesión", "Launch Crox at sign-in"), tr(lang, "Iniciar Crox automáticamente cuando inicies sesión.", "Start Crox automatically when you sign in."), 92.0, "auto_start", &mut s.auto_start, changed);
    toggle_row(ui, tr(lang, "Iniciar minimizado cuando se inicie automáticamente", "Start minimized on automatic launch"), tr(lang, "Iniciar Crox minimizado en la bandeja del sistema cuando se inicie automáticamente con Windows.", "Start Crox minimized to the system tray on automatic Windows startup."), 92.0, "start_min", &mut s.start_minimized, changed);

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
    row(ui, tr(lang, "Canal de lanzamientos", "Release channel"), tr(lang, "Prueba nuevas novedades antes de que estén disponibles para el resto del mundo.", "Try new features before they are available to everyone else."), 86.0, |ui, rect| {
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
    let discord_es = if narrow_general { "Comparte tu actividad de juego en Discord. Revisa la privacidad de Discord para controlar quién la ve." } else { "Comparte los juegos a los que juegas a través de Crox, el tiempo transcurrido, la marca Crox y enlaces a juegos o mapas. Revisa el aviso antes de empezar a compartir. La configuración de privacidad de Discord controla quién puede ver tu actividad." };
    let discord_en = if narrow_general { "Share your game activity on Discord. Review Discord privacy settings to control who can see it." } else { "Share the games you play through Crox, elapsed time, the Crox brand and links to games or maps. Check the notice before sharing. Discord privacy settings control who can see your activity." };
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
            for (i, (val, label)) in [(false, "Alt+O"), (true, "Alt+`")].iter().enumerate() {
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
    row(ui, tr(lang, "Tecla de acceso rápido de voz", "Voice shortcut"), tr(lang, "Atajo usado para activar la entrada de voz del asistente.", "Shortcut used to activate assistant voice input."), 76.0, |ui, rect| {
        let pill = Rect::from_center_size(Pos2::new(rect.right() - 48.0, rect.center().y), Vec2::new(64.0, 28.0));
        ui.painter().rect_filled(pill, 7.0, col([32, 38, 47]));
        ui.painter().text(pill.center(), Align2::CENTER_CENTER, "Alt V", fid(12.0, FONT_SEMI), WHITE);
    });
    {
        let before = app.state.settings.game_guide_enabled;
        let mut disabled = !before;
        toggle_row(ui, tr(lang, "Desactivar la Guía del juego", "Disable game guide"), tr(lang, "Oculta las sugerencias de la guía del juego con IA.", "Hide AI game-guide suggestions."), 80.0, "guide_disabled", &mut disabled, changed);
        if disabled == before { app.state.settings.game_guide_enabled = !disabled; *changed = true; }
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
    ui.add_space(10.0);
    section_title(ui, tr(lang, "Tema y apariencia", "Theme and appearance"), tr(lang, "Paleta visual, animaciones y respuesta sonora de la interfaz.", "Visual palette, animations and interface sound feedback."));
    let narrow_pers = ui.available_width() < 560.0;
    let theme_desc_es = if narrow_pers { "13 temas inspirados en Wand 12.82.0." } else { "13 temas de Crox heredados de la paleta de Wand 12.82.0. El tema Ultrabeam reproduce la captura original." };
    let theme_desc_en = if narrow_pers { "13 themes inspired by Wand 12.82.0." } else { "13 Crox themes based on Wand 12.82.0 palettes. The Ultrabeam theme reproduces the reference capture." };
    row(ui, tr(lang, "Tema de la interfaz", "Interface theme"), tr(lang, theme_desc_es, theme_desc_en), 86.0, |ui, rect| {
        let names: Vec<(usize, String)> = WandTheme::ALL.iter().enumerate().map(|(i, t)| (i, t.palette().name.to_string())).collect();
        let current = app.state.settings.theme.palette().name;
        let r = if narrow_pers { Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y + 8.0), Vec2::new(168.0, 28.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 140.0, rect.center().y), Vec2::new(244.0, 32.0)) };
        if let Some(v) = combo(ui, r, "theme", current, &names) {
            if let Some(t) = WandTheme::ALL.get(v) {
                app.state.settings.theme = *t;
                *changed = true;
            }
        }
    });
    let (strip, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 60.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.text(Pos2::new(strip.left() + 4.0, strip.top() + 2.0), Align2::LEFT_TOP, tr(lang, "Paletas disponibles", "Available palettes"), fid(11.0, FONT_SEMI), col([132, 140, 153]));
    for (i, theme) in WandTheme::ALL.iter().enumerate() {
        let tp = theme.palette();
        let center = Pos2::new(strip.left() + 22.0 + i as f32 * 44.0, strip.top() + 38.0);
        let hit = Rect::from_center_size(center, Vec2::new(36.0, 36.0));
        let resp = ui.interact(hit, ui.id().with(("crox_theme_swatch", i)), Sense::click());
        let active = app.state.settings.theme == *theme;
        painter.circle_filled(center, if resp.hovered() { 14.0 } else { 12.0 }, col(tp.accent));
        if active {
            painter.circle_stroke(center, 15.0, Stroke::new(2.0_f32, Color32::WHITE));
        }
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            app.state.settings.theme = *theme;
            *changed = true;
        }
    }
    let s = &mut app.state.settings;
    toggle_row(ui, tr(lang, "Efectos y animaciones", "Effects and animations"), tr(lang, "Transiciones suaves, resplandores al pasar el cursor y desplazamiento animado.", "Smooth transitions, hover glows and animated scrolling."), 86.0, "animations", &mut s.animations_enabled, changed);
    toggle_row(ui, tr(lang, "Sonido de la interfaz", "Interface sounds"), tr(lang, "Feedback sonoro Win32 al activar mods, guardar y navegar.", "Win32 audio feedback when toggling mods, saving and navigating."), 86.0, "sound", &mut s.sound_enabled, changed);
    row(ui, tr(lang, "Paquete de sonido", "Sound pack"), tr(lang, "Elige el timbre de los avisos y prueba el sonido seleccionado.", "Choose the cue timbre and test the selected sound."), 90.0, |ui, rect| {
        let packs: Vec<(usize, String)> = SoundPack::ALL.iter().enumerate().map(|(i, sp)| (i, sp.label().to_string())).collect();
        let cur = app.state.settings.sound_pack.label();
        let narrow = rect.width() < 560.0;
        let r = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 112.0, rect.center().y + 8.0), Vec2::new(116.0, 28.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 166.0, rect.center().y), Vec2::new(210.0, 32.0)) };
        if let Some(v) = combo(ui, r, "sound_pack", cur, &packs) {
            if let Some(sp) = SoundPack::ALL.get(v) {
                app.state.settings.sound_pack = *sp;
                *changed = true;
                app.cue(AudioCue::Enable);
            }
        }
        let test = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 29.0, rect.center().y + 8.0), Vec2::new(54.0, 28.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 42.0, rect.center().y), Vec2::new(64.0, 32.0)) };
        if button(ui, test, tr(lang, "Probar", "Test"), false) {
            app.cue(AudioCue::Execute);
        }
    });
    let s = &mut app.state.settings;
    toggle_row(ui, tr(lang, "Guardar estado de mods", "Persist mod states"), tr(lang, "Recuerda los mods activados y sus valores entre sesiones.", "Remember enabled mods and their values between sessions."), 86.0, "save_mods", &mut s.save_mods_enabled, changed);
}

fn highlights(app: &mut CroxApp, ui: &mut Ui, changed: &mut bool, lang: Language) {
    section_title(ui, tr(lang, "Momentos destacados instantáneos", "Instant highlights"), tr(lang, "Captura tus mejores momentos a demanda con un atajo de teclado.", "Capture your best moments on demand with a hotkey."));
    {
        let s = &mut app.state.settings;
        toggle_row(ui, tr(lang, "Activar Momentos destacados instantáneos", "Enable instant highlights"), tr(lang, "Guarda tus momentos de juego con solo pulsar una tecla de acceso rápido.", "Save gameplay moments with a single hotkey press."), 88.0, "auto_highlights", &mut s.auto_highlights_enabled, changed);
    }
    {
        let duration = &mut app.state.settings.clip_buffer_secs;
        row(ui, tr(lang, "Duración del destacado", "Highlight duration"), tr(lang, "Selecciona la duración de los momentos destacados del juego.", "Select the duration of captured game highlights."), 126.0, |ui, rect| {
            let options = [(15u32, tr(lang, "Últimos 15 segundos", "Last 15 seconds")), (30, tr(lang, "Últimos 30 segundos", "Last 30 seconds")), (60, tr(lang, "Último 1 minuto", "Last 1 minute")), (120, tr(lang, "Últimos 2 minutos", "Last 2 minutes"))];
            for (i, (secs, label)) in options.iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(rect.right() - 188.0, rect.top() + 8.0 + i as f32 * 27.0), Vec2::new(188.0, 24.0));
                if radio_line(ui, r, &format!("dur_{secs}"), *duration == *secs, label) && *duration != *secs { *duration = *secs; *changed = true; }
            }
        });
    }
    row(ui, tr(lang, "Atajo de teclado para momento destacado instantáneo", "Instant highlight hotkey"), tr(lang, "Selecciona el atajo de teclado usado para capturar tus momentos destacados.", "Select the shortcut used to capture your highlights."), 78.0, |ui, rect| {
        let pill = Rect::from_center_size(Pos2::new(rect.right() - 60.0, rect.center().y), Vec2::new(72.0, 28.0));
        ui.painter().rect_filled(pill, 7.0, col([32, 38, 47]));
        ui.painter().text(pill.center(), Align2::CENTER_CENTER, "Ctrl \\", fid(12.0, FONT_SEMI), WHITE);
    });
    {
        let s = &mut app.state.settings;
        toggle_row(ui, tr(lang, "Activar pines destacados en el mapa", "Enable highlight pins on the map"), tr(lang, "Crea automáticamente pines en el mapa donde has capturado un momento destacado. Solo compatible con juegos con Ubicación en directo y un mapa.", "Automatically pins highlights on the map. Only for games with live location and map support."), 98.0, "highlight_pins_on_map", &mut s.highlight_pins_on_map, changed);
    }
    ui.add_space(14.0);
    section_title(ui, tr(lang, "Destacados automáticos", "Automatic highlights"), tr(lang, "Deja que Crox capture tus mejores momentos automáticamente.", "Let Crox capture your best moments automatically."));
    {
        let s = &mut app.state.settings;
        toggle_row(ui, tr(lang, "Activar Destacados automáticos", "Enable automatic highlights"), tr(lang, "Marca automáticamente eventos Tier A y guarda clips de los momentos importantes.", "Automatically mark Tier A events and save clips of important moments."), 88.0, "auto_highlight_events", &mut s.auto_highlight_events, changed);
        toggle_row(ui, tr(lang, "Capturar audio del clip", "Capture clip audio"), tr(lang, "Incluye la pista de audio del sistema en los clips guardados.", "Include the system audio track in saved clips."), 80.0, "clip_audio", &mut s.auto_clip_audio, changed);
    }
    let cfg_clip = &mut app.state.settings;
    row(ui, tr(lang, "Duración del búfer", "Buffer duration"), tr(lang, "Segundos de grabación temporal que se conservan antes de cada evento destacado.", "Seconds of rolling recording kept before each highlight event."), 84.0, |ui, rect| {
        stepper(ui, rect, "clip_buffer", &mut cfg_clip.clip_buffer_secs, 5, 120, 5, "s", changed);
    });
    row(ui, tr(lang, "Carpeta de capturas", "Captures folder"), &app.state.settings.capture_folder.clone(), 88.0, |ui, rect| {
        let b = Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y), Vec2::new(152.0, 34.0));
        if button(ui, b, tr(lang, "Abrir carpeta", "Open folder"), false) {
            let _ = crox_process::open_folder(&app.state.settings.capture_folder, true);
        }
    });
    ui.add_space(10.0);
    ui.label(RichText::new(tr(lang, "Los archivos .mp4/.mkv/.webm/.png/.jpg de esta carpeta aparecen en Mejores momentos y se pueden reproducir o eliminar desde Crox.", "Media files (.mp4/.mkv/.webm/.png/.jpg) in this folder appear under Highlights and can be played or removed from Crox.")).color(col([132, 140, 153])).size(11.5));
}

fn sessions(app: &mut CroxApp, ui: &mut Ui, changed: &mut bool, lang: Language) {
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
    row(ui, tr(lang, "Nombre de perfil", "Profile name"), tr(lang, "Nombre visible en la barra superior y en los informes locales.", "Display name shown in the title bar and local reports."), 86.0, |ui, rect| {
        let narrow = rect.width() < 560.0;
        let r = if narrow { Rect::from_center_size(Pos2::new(rect.right() - 86.0, rect.center().y + 8.0), Vec2::new(168.0, 30.0)) } else { Rect::from_center_size(Pos2::new(rect.right() - 130.0, rect.center().y), Vec2::new(244.0, 34.0)) };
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
    toggle_row(ui, tr(lang, "Notificaciones", "Notifications"), tr(lang, "Activa o silencia todos los avisos de Crox.", "Enable or mute all Crox notifications."), 86.0, "notif_all", &mut s.notifications_enabled, changed);
    toggle_row(ui, tr(lang, "Actualizaciones de juegos y biblioteca", "Game and library updates"), tr(lang, "Avisa cuando un juego instalado cambia de versión o se añade a la biblioteca.", "Notify when an installed game changes version or is added to the library."), 92.0, "notif_upd", &mut s.notify_updates, changed);
    toggle_row(ui, tr(lang, "Momentos destacados y capturas", "Highlights and captures"), tr(lang, "Avisa cuando se guarda un clip o un momento destacado nuevo.", "Notify when a new clip or highlight is saved."), 92.0, "notif_hl", &mut s.notify_highlights, changed);
    toggle_row(ui, tr(lang, "Sonido de notificación", "Notification sound"), tr(lang, "Reproduce un aviso sonoro al mostrar una notificación.", "Play a sound cue when a notification is shown."), 86.0, "notif_snd", &mut s.notify_sound, changed);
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
