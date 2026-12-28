use chrono::Local;
use crox_core::i18n::tr;
use crox_core::model::MapPin;
use egui::{CornerRadius, Pos2, RichText, Stroke, Vec2};

use crate::app::CroxApp;
use crate::ui::{badge, card, col, section_title};

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();

    ui.horizontal(|ui| {
        section_title(ui, &p, tr(lang, "Mapas interactivos", "Interactive Maps"), Some(tr(lang, "Haz clic en el mapa para inspeccionar o añadir marcadores persistentes.", "Click the map to inspect or place persistent waypoints.")));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.selectable_label(app.map_add_mode, tr(lang, "+ Modo añadir pin", "+ Add pin mode")).clicked() {
                app.map_add_mode = !app.map_add_mode;
            }
        });
    });

    let map_games: Vec<(String, String)> = app.state.games.iter().filter(|g| g.features.map).map(|g| (g.id.clone(), g.title.clone())).collect();
    ui.horizontal_wrapped(|ui| {
        for (id, title) in map_games {
            if ui.selectable_label(app.selected_map_game == id, title).clicked() {
                app.selected_map_game = id;
                app.selected_pin_id = None;
            }
        }
    });
    ui.add_space(10.0);

    if app.map_add_mode {
        card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                ui.label(tr(lang, "Etiqueta:", "Label:"));
                ui.add(egui::TextEdit::singleline(&mut app.new_pin_label).hint_text("Cofre / Jefe").desired_width(170.0));
                ui.label(tr(lang, "Categoría:", "Category:"));
                ui.add(egui::TextEdit::singleline(&mut app.new_pin_cat).desired_width(130.0));
                ui.label(tr(lang, "Notas:", "Notes:"));
                ui.add(egui::TextEdit::singleline(&mut app.new_pin_notes).desired_width(220.0));
                badge(ui, tr(lang, "CLIC EN EL MAPA", "CLICK MAP"), col(p.accent), col(p.accent_text));
            });
        });
        ui.add_space(8.0);
    }

    let pins: Vec<MapPin> = app.state.map_pins.iter().filter(|pin| pin.game_id == app.selected_map_game).cloned().collect();
    let mut added_pin: Option<(f32, f32)> = None;
    let mut del_pin: Option<String> = None;

    ui.columns(2, |cols| {
        card(&mut cols[0], &p, |ui| {
            let avail = Vec2::new(ui.available_width().max(260.0), 400.0);
            let (rect, canvas_resp) = ui.allocate_exact_size(avail, egui::Sense::click());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(10), col(p.canvas));

            for i in 1..8 {
                let t = i as f32 / 8.0;
                let x = rect.left() + t * rect.width();
                let y = rect.top() + t * rect.height();
                painter.line_segment([Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], Stroke::new(0.7_f32, col(p.border)));
                painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(0.7_f32, col(p.border)));
            }

            let mut pin_clicked = false;
            for pin in &pins {
                let pos = Pos2::new(rect.left() + pin.x * rect.width(), rect.top() + pin.y * rect.height());
                let sel = app.selected_pin_id.as_deref() == Some(pin.id.as_str());
                let hit = egui::Rect::from_center_size(pos, Vec2::splat(26.0));
                if ui.interact(hit, ui.id().with(&pin.id), egui::Sense::click()).clicked() {
                    app.selected_pin_id = Some(pin.id.clone());
                    pin_clicked = true;
                }
                painter.circle_filled(pos, if sel { 15.0 } else { 11.0 }, col(p.accent_soft));
                painter.circle_filled(pos, if sel { 9.5 } else { 7.0 }, if sel { col(p.accent) } else { col(p.cyan) });
                painter.text(pos + Vec2::new(0.0, -14.0), egui::Align2::CENTER_BOTTOM, &pin.label, egui::FontId::proportional(11.5), col(p.text_primary));
            }

            if !pin_clicked && app.map_add_mode && canvas_resp.clicked() {
                if let Some(pt) = canvas_resp.interact_pointer_pos() {
                    let nx = ((pt.x - rect.left()) / rect.width()).clamp(0.03, 0.97);
                    let ny = ((pt.y - rect.top()) / rect.height()).clamp(0.03, 0.97);
                    added_pin = Some((nx, ny));
                }
            }
        });

        card(&mut cols[1], &p, |ui| {
            ui.label(RichText::new(format!("{} ({})", tr(lang, "Marcadores", "Pins"), pins.len())).size(16.0).strong());
            ui.add_space(6.0);
            for pin in &pins {
                let sel = app.selected_pin_id.as_deref() == Some(pin.id.as_str());
                if ui.selectable_label(sel, format!("● {} ({})", pin.label, pin.category)).clicked() {
                    app.selected_pin_id = Some(pin.id.clone());
                }
            }
            ui.add_space(12.0);
            ui.separator();
            if let Some(sel_id) = app.selected_pin_id.clone() {
                if let Some(pin) = app.state.map_pins.iter_mut().find(|x| x.id == sel_id) {
                    ui.add_space(6.0);
                    badge(ui, &pin.category, col(p.accent_soft), col(p.accent));
                    ui.label(RichText::new(&pin.label).size(17.0).strong());
                    if ui.add(egui::TextEdit::multiline(&mut pin.notes).desired_rows(3).desired_width(f32::INFINITY)).changed() {
                        app.dirty = true;
                    }
                    ui.label(RichText::new(format!("Coord: ({:.2}, {:.2})", pin.x, pin.y)).color(col(p.text_muted)).size(11.5));
                    if ui.button(tr(lang, "🗑 Eliminar pin", "🗑 Delete pin")).clicked() {
                        del_pin = Some(sel_id);
                    }
                }
            } else {
                ui.label(RichText::new(tr(lang, "Selecciona un marcador o activa + Modo añadir pin.", "Select a pin or enable + Add pin mode.")).color(col(p.text_muted)));
            }
        });
    });

    if let Some((nx, ny)) = added_pin {
        let lbl = if app.new_pin_label.trim().is_empty() { format!("Pin {}", pins.len() + 1) } else { app.new_pin_label.trim().to_string() };
        let id = format!("pin-{}", Local::now().timestamp_millis());
        app.state.map_pins.push(MapPin {
            id: id.clone(),
            game_id: app.selected_map_game.clone(),
            label: lbl.clone(),
            category: if app.new_pin_cat.trim().is_empty() { "Nota".into() } else { app.new_pin_cat.trim().to_string() },
            x: nx,
            y: ny,
            notes: app.new_pin_notes.trim().to_string(),
        });
        app.selected_pin_id = Some(id);
        app.new_pin_label.clear();
        app.new_pin_notes.clear();
        app.mark_dirty();
        app.notify(format!("Marcador guardado: {lbl}"), false);
    }
    if let Some(id) = del_pin {
        app.state.map_pins.retain(|x| x.id != id);
        app.selected_pin_id = None;
        app.mark_dirty();
    }
}