use crox_core::i18n::tr;
use crox_core::model::{FocusDotColor, FocusDotStyle, ModKind};
use crox_process::AudioCue;
use egui::{Color32, CornerRadius, Margin, Pos2, RichText, Stroke, Vec2};

use crate::app::{CroxApp, Route};
use crate::ui::{badge, card, col, section_title, toggle_switch};

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();

    section_title(
        ui,
        &p,
        tr(lang, "Overlay HUD Flotante + Focus Dot", "Floating Overlay HUD + Focus Dot"),
        Some(tr(lang, "Ventana nativa independiente siempre encima (Alt+O) y mira de accesibilidad.", "Independent native always-on-top window (Alt+O) and accessibility reticle.")),
    );

    let mut changed = false;
    ui.columns(2, |cols| {
        card(&mut cols[0], &p, |ui| {
            ui.label(RichText::new(tr(lang, "Controles del Overlay", "Overlay Controls")).size(15.5).strong());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if toggle_switch(ui, &p, &mut app.state.settings.overlay_window_open) { changed = true; }
                ui.label(tr(lang, "Abrir ventana flotante HUD siempre encima (Alt+O)", "Open always-on-top floating HUD window (Alt+O)"));
            });
            ui.horizontal(|ui| {
                if toggle_switch(ui, &p, &mut app.state.settings.focus_dot_enabled) { changed = true; }
                ui.label(tr(lang, "Activar mira central (Focus Dot)", "Enable center Focus Dot reticle"));
            });
            ui.add_space(8.0);
            ui.label(tr(lang, "Estilo:", "Style:"));
            ui.horizontal(|ui| {
                for (st, lbl) in [(FocusDotStyle::Dot, tr(lang, "Punto", "Dot")), (FocusDotStyle::Crosshair, tr(lang, "Punto de mira", "Crosshair")), (FocusDotStyle::Grid, tr(lang, "Cuadrícula", "Grid"))] {
                    if ui.selectable_label(app.state.settings.focus_dot_style == st, lbl).clicked() { app.state.settings.focus_dot_style = st; changed = true; }
                }
            });
            ui.label(tr(lang, "Color:", "Color:"));
            ui.horizontal(|ui| {
                for (c, lbl) in [(FocusDotColor::Lime, tr(lang, "Verde claro", "Light green")), (FocusDotColor::White, tr(lang, "Blanco", "White")), (FocusDotColor::Yellow, tr(lang, "Amarillo", "Yellow")), (FocusDotColor::Cyan, tr(lang, "Cian", "Cyan"))] {
                    if ui.selectable_label(app.state.settings.focus_dot_color == c, lbl).clicked() { app.state.settings.focus_dot_color = c; changed = true; }
                }
            });
            ui.label(tr(lang, "Tamaño:", "Size:"));
            if ui.add(egui::Slider::new(&mut app.state.settings.focus_dot_size, 4.0..=36.0).suffix(" px")).changed() { changed = true; }
            ui.label(tr(lang, "Opacidad:", "Opacity:"));
            if ui.add(egui::Slider::new(&mut app.state.settings.focus_dot_opacity, 0.2..=1.0)).changed() { changed = true; }
        });

        card(&mut cols[1], &p, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr(lang, "Vista previa", "Preview")).size(15.5).strong());
                badge(ui, "VIEWPORT NATIVO", col(p.accent_soft), col(p.accent));
            });
            ui.add_space(8.0);
            let avail = Vec2::new(ui.available_width().max(240.0), 220.0);
            let (rect, _) = ui.allocate_exact_size(avail, egui::Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(10), col(p.canvas));
            let base = app.state.settings.focus_dot_color.rgb();
            let a = (app.state.settings.focus_dot_opacity * 255.0) as u8;
            draw_reticle(&painter, rect.center(), app.state.settings.focus_dot_style, Color32::from_rgba_unmultiplied(base[0], base[1], base[2], a), app.state.settings.focus_dot_size);
        });
    });

    if changed { app.mark_dirty(); }
}

/// Real separate always-on-top OS window powered by egui immediate viewport.
pub fn render_floating_hud(app: &mut CroxApp, ctx: &egui::Context) {
    let p = app.palette();
    let vp_id = egui::ViewportId::from_hash_of("crox_floating_hud");
    let builder = egui::ViewportBuilder::default()
        .with_title("Crox HUD")
        .with_inner_size([320.0, 420.0])
        .with_always_on_top();

    let target_id = if let Some(ref s) = app.active_session {
        Some(s.game_id.clone())
    } else if let Route::Game(ref id) = app.route {
        Some(id.clone())
    } else {
        app.state.games.first().map(|g| g.id.clone())
    };

    ctx.show_viewport_immediate(vp_id, builder, |vctx, _class| {
        if vctx.input(|i| i.viewport().close_requested()) {
            app.state.settings.overlay_window_open = false;
            app.mark_dirty();
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(col(p.canvas)).inner_margin(Margin::same(12)))
            .show(vctx, |ui| {
                ui.horizontal(|ui| {
                    badge(ui, "CROX HUD", col(p.accent), col(p.accent_text));
                    ui.label(RichText::new("Alt+O").color(col(p.text_muted)).size(11.0));
                });
                ui.add_space(8.0);
                if let Some(ref gid) = target_id {
                    let mut changed = false;
                    let mut cue: Option<AudioCue> = None;
                    if let Some(g) = app.state.find_game_mut(gid) {
                        ui.label(RichText::new(&g.title).strong().size(15.0));
                        ui.separator();
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for m in &mut g.mods {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&m.hotkey).color(col(p.accent)).size(11.0).strong());
                                    ui.add(egui::Label::new(RichText::new(&m.name_es).size(12.5)).truncate());
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if let ModKind::Toggle { enabled } = &mut m.kind {
                                            if toggle_switch(ui, &p, enabled) {
                                                changed = true;
                                                cue = Some(if *enabled { AudioCue::Enable } else { AudioCue::Disable });
                                            }
                                        }
                                    });
                                });
                            }
                        });
                    }
                    if changed { app.mark_dirty(); }
                    if let Some(c) = cue { app.cue(c); }
                }
            });
    });
}

pub fn paint_focus_dot(app: &CroxApp, ctx: &egui::Context) {
    let base = app.state.settings.focus_dot_color.rgb();
    let a = (app.state.settings.focus_dot_opacity * 255.0) as u8;
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("crox_focus_dot")));
    draw_reticle(&painter, ctx.screen_rect().center(), app.state.settings.focus_dot_style, Color32::from_rgba_unmultiplied(base[0], base[1], base[2], a), app.state.settings.focus_dot_size);
}

fn draw_reticle(painter: &egui::Painter, center: Pos2, style: FocusDotStyle, color: Color32, size: f32) {
    match style {
        FocusDotStyle::Dot => { painter.circle_filled(center, (size * 0.35).max(3.0), color); }
        FocusDotStyle::Crosshair => {
            let gap = 4.0;
            let s = Stroke::new(2.0_f32, color);
            painter.line_segment([center + Vec2::new(-size, 0.0), center + Vec2::new(-gap, 0.0)], s);
            painter.line_segment([center + Vec2::new(gap, 0.0), center + Vec2::new(size, 0.0)], s);
            painter.line_segment([center + Vec2::new(0.0, -size), center + Vec2::new(0.0, -gap)], s);
            painter.line_segment([center + Vec2::new(0.0, gap), center + Vec2::new(0.0, size)], s);
            painter.circle_filled(center, 2.0, color);
        }
        FocusDotStyle::Grid => {
            let s = Stroke::new(1.2_f32, color);
            let r = size * 1.1;
            painter.rect_stroke(egui::Rect::from_center_size(center, Vec2::splat(r * 2.0)), 2.0, s, egui::StrokeKind::Middle);
            painter.line_segment([center + Vec2::new(-r, 0.0), center + Vec2::new(r, 0.0)], s);
            painter.line_segment([center + Vec2::new(0.0, -r), center + Vec2::new(0.0, r)], s);
        }
    }
}