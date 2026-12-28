use chrono::Local;
use crox_core::i18n::tr;
use crox_core::model::MapPin;
use egui::{Color32, CornerRadius, FontId, Pos2, Rect, RichText, Stroke, Vec2};

use crate::app::CroxApp;
use crate::ui::{badge, card, col, section_title};

const PIN_COLORS: [Color32; 6] = [
    Color32::from_rgb(236, 72, 153),
    Color32::from_rgb(250, 204, 21),
    Color32::from_rgb(52, 211, 153),
    Color32::from_rgb(96, 165, 250),
    Color32::from_rgb(248, 113, 113),
    Color32::from_rgb(192, 132, 252),
];

fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 * (1.0 - t) + b.r() as f32 * t) as u8,
        (a.g() as f32 * (1.0 - t) + b.g() as f32 * t) as u8,
        (a.b() as f32 * (1.0 - t) + b.b() as f32 * t) as u8,
    )
}

fn hash_bytes(bytes: &[u8]) -> u32 {
    let mut h: u32 = 2166136261;
    for b in bytes {
        h ^= *b as u32;
        h = h.wrapping_mul(16777619);
    }
    h.max(1)
}

fn pin_matches(pin: &MapPin, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let q = query.to_lowercase();
    pin.label.to_lowercase().contains(&q)
        || pin.category.to_lowercase().contains(&q)
        || pin.notes.to_lowercase().contains(&q)
}

fn paint_procedural_map(painter: &egui::Painter, rect: Rect, app: &CroxApp, game_title: &str, zoom: f32, pan: Vec2) {
    let p = app.palette();
    let lang = app.lang();
    let center = rect.center();
    let to_screen = |nx: f32, ny: f32| -> Pos2 {
        center + Vec2::new((nx - 0.5) * rect.width() * zoom, (ny - 0.5) * rect.height() * zoom) + pan
    };

    // Fondo: degradado oscuro con tinte del acento del tema.
    let top = mix(Color32::from_rgb(11, 17, 26), col(p.accent), 0.08);
    let bottom = Color32::from_rgb(17, 27, 35);
    for band in 0..24 {
        let t0 = band as f32 / 24.0;
        let t1 = (band + 1) as f32 / 24.0;
        let r = Rect::from_min_max(
            Pos2::new(rect.left(), rect.top() + t0 * rect.height()),
            Pos2::new(rect.right(), rect.top() + t1 * rect.height() + 1.0),
        );
        painter.rect_filled(r, 0.0, mix(top, bottom, t0));
    }

    // Terreno procedural determinista por juego y por marcadores guardados.
    let seed = hash_bytes(game_title.as_bytes()).rotate_left(app.state.map_pins.iter().filter(|x| x.game_id == app.selected_map_game).count() as u32);
    let mut state = seed;
    let mut rng = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let cols = 18;
    let rows = 12;
    let cell_w = 1.0 / cols as f32;
    let cell_h = 1.0 / rows as f32;
    for j in 0..rows {
        for i in 0..cols {
            let r = rng();
            let edge = (i == 0 || j == 0 || i == cols - 1 || j == rows - 1) as u32;
            if edge == 1 {
                continue;
            }
            let build = r % 100;
            if build < 46 {
                // Bloques de edificios/estructuras.
                let x0 = i as f32 * cell_w + 0.008;
                let y0 = j as f32 * cell_h + 0.012;
                let x1 = x0 + cell_w - 0.016;
                let y1 = y0 + cell_h - 0.024;
                let tone = 0.25 + ((r >> 8) % 45) as f32 / 100.0;
                let base = mix(Color32::from_rgb(25, 38, 48), col(p.accent), 0.14);
                let r0 = Rect::from_min_max(to_screen(x0, y0), to_screen(x1, y1));
                painter.rect_filled(r0, CornerRadius::same(3), mix(base, Color32::from_rgb(90, 130, 146), tone * 0.45));
                let hi = Rect::from_min_max(to_screen(x0 + 0.003, y0 + 0.004), to_screen(x1 - 0.003, y0 + 0.006));
                painter.rect_filled(hi, 0.0, alpha(Color32::WHITE, 20));
            } else if build < 62 {
                // Patios / plazas con color terraza.
                let x0 = i as f32 * cell_w + 0.006;
                let y0 = j as f32 * cell_h + 0.009;
                let x1 = x0 + cell_w - 0.012;
                let y1 = y0 + cell_h - 0.018;
                let r0 = Rect::from_min_max(to_screen(x0, y0), to_screen(x1, y1));
                painter.rect_filled(r0, CornerRadius::same(4), Color32::from_rgba_unmultiplied(56, 78, 68, 90));
            }
        }
    }

    // Cuadrícula táctica.
    for k in 1..12 {
        let t = k as f32 / 12.0;
        let a = to_screen(t, 0.0);
        let b = to_screen(t, 1.0);
        painter.line_segment([a, b], Stroke::new(0.65_f32, alpha(Color32::from_rgb(170, 200, 220), 26)));
    }
    for k in 1..8 {
        let t = k as f32 / 8.0;
        let a = to_screen(0.0, t);
        let b = to_screen(1.0, t);
        painter.line_segment([a, b], Stroke::new(0.65_f32, alpha(Color32::from_rgb(170, 200, 220), 26)));
    }

    // Río serpenteante.
    let river_pts: Vec<Pos2> = (0..=32)
        .map(|i| {
            let t = i as f32 / 32.0;
            let wy = 0.18 + t * 0.68 + 0.045 * ((t * std::f32::consts::TAU * 1.6) + 0.5).sin();
            let wx = 0.34 + 0.52 * t + 0.035 * (t * 9.0).sin();
            to_screen(wx, wy)
        })
        .collect();
    painter.add(egui::Shape::line(river_pts.iter().copied().take(32).collect(), Stroke::new((8.0_f32 * zoom).min(22.0), alpha(Color32::from_rgb(36, 108, 142), 165))));
    painter.add(egui::Shape::line(river_pts.iter().copied().skip(1).collect(), Stroke::new((2.6_f32 * zoom).min(8.0), alpha(Color32::from_rgb(120, 205, 230), 135))));

    // Caminos principales.
    let roads: [[(f32, f32); 2]; 3] = [
        [(0.04, 0.72), (0.63, 0.36)],
        [(0.14, 0.16), (0.86, 0.82)],
        [(0.23, 0.56), (0.88, 0.48)],
    ];
    for seg in roads {
        painter.line_segment([to_screen(seg[0].0, seg[0].1), to_screen(seg[1].0, seg[1].1)], Stroke::new((5.5_f32 * zoom).min(14.0), Color32::from_rgba_unmultiplied(78, 82, 86, 170)));
        painter.line_segment([to_screen(seg[0].0, seg[0].1), to_screen(seg[1].0, seg[1].1)], Stroke::new(1.0_f32, alpha(Color32::from_rgb(230, 214, 150), 120)));
    }

    // Etiquetas de zona que acompañan al zoom.
    let zones = [
        (0.14, 0.14, "SECTOR NORTE", "NORTH SECTOR"),
        (0.72, 0.19, "ZONA PORTUARIA", "HARBOR ZONE"),
        (0.08, 0.86, "RUINAS", "RUINS"),
        (0.68, 0.88, "SECTOR SUR", "SOUTH SECTOR"),
    ];
    for (zx, zy, es, en) in zones {
        let pos = to_screen(zx, zy);
        if rect.contains(pos) {
            painter.text(pos, egui::Align2::LEFT_BOTTOM, tr(lang, es, en), FontId::monospace(9.5), alpha(Color32::from_rgb(170, 210, 220), 120));
        }
    }

    // Pines: todos los del juego; atenuados si no coinciden con la búsqueda.
    let query = app.map_search.trim().to_lowercase();
    for (idx, pin) in app.state.map_pins.iter().filter(|pn| pn.game_id == app.selected_map_game).enumerate() {
        let pos = to_screen(pin.x, pin.y);
        if !rect.contains(pos) {
            continue;
        }
        let selected = app.selected_pin_id.as_deref() == Some(pin.id.as_str());
        let matched = pin_matches(pin, &query);
        let c = PIN_COLORS[idx % PIN_COLORS.len()];
        let dim = if matched { 1.0_f32 } else { 0.28_f32 };
        let pulse = if selected && app.motion_enabled() { 1.0 + 0.12 * ((ui_time_secs() * 4.0).sin()) } else { 1.0 };
        painter.circle_filled(pos, if selected { 15.0 * pulse } else { 10.5 }, alpha(c, (55.0 * dim) as u8));
        if selected {
            painter.circle_stroke(pos, 17.0 * pulse, Stroke::new(1.6_f32, alpha(c, (230.0 * dim) as u8)));
        }
        painter.circle_filled(pos, if selected { 7.5 } else { 6.0 }, alpha(Color32::from_rgb(12, 18, 26), (220.0 * dim) as u8));
        painter.circle_filled(pos, if selected { 5.2 } else { 4.2 }, alpha(if selected { c } else { mix(c, Color32::WHITE, 0.2) }, (255.0 * dim) as u8));

        let galley = painter.layout_no_wrap(pin.label.clone(), FontId::proportional(11.5), alpha(col(p.text_primary), (240.0 * dim) as u8));
        let label_center = pos + Vec2::new(0.0, -18.0 - if selected { 3.0 } else { 0.0 });
        let bg = Rect::from_center_size(label_center, galley.size() + Vec2::new(12.0, 5.0));
        painter.rect_filled(bg, CornerRadius::same(5), alpha(Color32::from_rgb(10, 15, 24), (190.0 * dim) as u8));
        painter.galley(bg.min + Vec2::new(6.0, 2.5), galley, Color32::TRANSPARENT);
    }

    // HUD: barra superior, brújula y escala.
    painter.text(rect.left_top() + Vec2::new(12.0, 10.0), egui::Align2::LEFT_TOP, tr(lang, "MAPA TÁCTICO", "TACTICAL MAP"), FontId::monospace(10.0), alpha(Color32::from_rgb(180, 225, 235), 185));
    let compass = rect.right_top() + Vec2::new(-30.0, 32.0);
    painter.circle_filled(compass, 17.0, alpha(Color32::from_rgb(10, 18, 28), 190));
    painter.circle_stroke(compass, 17.0, Stroke::new(1.0_f32, alpha(Color32::from_rgb(130, 210, 225), 150)));
    painter.text(compass + Vec2::new(0.0, -1.0), egui::Align2::CENTER_CENTER, "N", FontId::monospace(11.0), col(p.accent));
    painter.line_segment([compass, compass + Vec2::new(0.0, -11.0)], Stroke::new(2.0_f32, col(p.accent)));
    let scale_x = rect.left_bottom().x + 14.0;
    let scale_y = rect.left_bottom().y - 16.0;
    painter.line_segment([Pos2::new(scale_x, scale_y), Pos2::new(scale_x + 70.0, scale_y)], Stroke::new(1.6_f32, alpha(Color32::WHITE, 190)));
    painter.text(Pos2::new(scale_x + 76.0, scale_y), egui::Align2::LEFT_CENTER, format!("{} · {:.0} m", tr(lang, "Escala", "Scale"), 120.0 / zoom as f32), FontId::monospace(9.5), alpha(Color32::WHITE, 170));
    painter.text(rect.right_bottom() + Vec2::new(-12.0, -10.0), egui::Align2::RIGHT_BOTTOM, tr(lang, "Rueda: zoom · Arrastrar: mover", "Wheel: zoom · Drag: pan"), FontId::proportional(10.5), alpha(Color32::WHITE, 150));
}

fn ui_time_secs() -> f32 {
    // Tiempo monótono de egui no disponible dentro del painter: utilizamos reloj local.
    (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f32()).unwrap_or(0.0)) % 3600.0
}

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();

    ui.horizontal(|ui| {
        section_title(ui, &p, tr(lang, "Mapas interactivos", "Interactive Maps"), Some(tr(lang, "Zoom, arrastre, búsqueda de marcadores y mapas procedurales por juego.", "Zoom, pan, waypoint search and per-game procedural maps.")));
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
                app.map_zoom = 1.0;
                app.map_pan = Vec2::ZERO;
                app.map_search.clear();
                app.map_center_pin = false;
            }
        }
    });
    ui.add_space(10.0);

    if app.map_add_mode {
        card(ui, &p, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr(lang, "Etiqueta:", "Label:"));
                ui.add(egui::TextEdit::singleline(&mut app.new_pin_label).hint_text("Cofre / Jefe").desired_width(170.0));
                ui.label(tr(lang, "Categoría:", "Category:"));
                ui.add(egui::TextEdit::singleline(&mut app.new_pin_cat).desired_width(130.0));
                ui.label(tr(lang, "Notas:", "Notes:"));
                ui.add(egui::TextEdit::singleline(&mut app.new_pin_notes).desired_width(220.0));
                badge(ui, tr(lang, "CLIC EN EL MAPA", "CLICK MAP"), col(p.accent), col(p.accent_text));
            });
            ui.label(RichText::new(tr(lang, "Con zoom o desplazamiento, haz clic en el terreno para colocar el pin en ese punto.", "When zoomed or panned, click the terrain to place the pin there.")).size(11.0).color(col(p.text_muted)));
        });
        ui.add_space(8.0);
    }

    let pins: Vec<MapPin> = app.state.map_pins.iter().filter(|pin| pin.game_id == app.selected_map_game).cloned().collect();
    let game_title = app.state.find_game(&app.selected_map_game).map(|g| g.title.clone()).unwrap_or_default();
    let mut added_pin: Option<(f32, f32)> = None;
    let mut del_pin: Option<String> = None;

    ui.columns(2, |cols| {
        card(&mut cols[0], &p, |ui| {
            ui.horizontal(|ui| {
                let zoom = app.map_zoom;
                if ui.small_button("−").on_hover_text(tr(lang, "Alejar", "Zoom out")).clicked() {
                    app.map_zoom = (app.map_zoom - 0.25).max(1.0);
                    if app.map_zoom <= 1.01 {
                        app.map_pan = Vec2::ZERO;
                    }
                }
                ui.label(RichText::new(format!("{:.0}%", zoom * 100.0)).font(FontId::monospace(12.0)).color(col(p.text_primary)));
                if ui.small_button("+").on_hover_text(tr(lang, "Acercar", "Zoom in")).clicked() {
                    app.map_zoom = (app.map_zoom + 0.25).min(4.0);
                }
                if ui.small_button(tr(lang, "Restablecer", "Reset")).clicked() {
                    app.map_zoom = 1.0;
                    app.map_pan = Vec2::ZERO;
                    app.map_center_pin = false;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(tr(lang, "Rueda para zoom", "Wheel to zoom")).size(11.0).color(col(p.text_muted)));
                });
            });
            ui.add_space(4.0);

            let avail = Vec2::new(ui.available_width().max(260.0), 470.0);
            let (rect, canvas_resp) = ui.allocate_exact_size(avail, egui::Sense::click_and_drag());
            let center = rect.center();

            if canvas_resp.hovered() {
                let wheel = ui.input(|i| i.smooth_scroll_delta.y);
                if wheel.abs() > 0.05 {
                    app.map_zoom = (app.map_zoom * (1.0 + wheel * 0.0018)).clamp(1.0, 4.0);
                }
            }
            let zoom = app.map_zoom;
            let max_pan = Vec2::new(rect.width() * (zoom - 1.0) * 0.5, rect.height() * (zoom - 1.0) * 0.5);
            if canvas_resp.dragged() && zoom > 1.0 {
                app.map_pan += canvas_resp.drag_delta();
                app.map_center_pin = false;
            }
            app.map_pan.x = app.map_pan.x.clamp(-max_pan.x, max_pan.x);
            app.map_pan.y = app.map_pan.y.clamp(-max_pan.y, max_pan.y);
            if zoom <= 1.001 {
                app.map_pan = Vec2::ZERO;
            }
            if app.map_center_pin {
                if let Some(sel) = app.state.map_pins.iter().find(|x| x.id == app.selected_pin_id.clone().unwrap_or_default()) {
                    app.map_pan = Vec2::new((0.5 - sel.x) * rect.width() * zoom, (0.5 - sel.y) * rect.height() * zoom);
                    app.map_pan.x = app.map_pan.x.clamp(-max_pan.x, max_pan.x);
                    app.map_pan.y = app.map_pan.y.clamp(-max_pan.y, max_pan.y);
                }
                app.map_center_pin = false;
            }
            let zoom = app.map_zoom;
            let pan = app.map_pan;
            let to_screen = |nx: f32, ny: f32| -> Pos2 {
                center + Vec2::new((nx - 0.5) * rect.width() * zoom, (ny - 0.5) * rect.height() * zoom) + pan
            };
            let to_world = |pt: Pos2| -> (f32, f32) {
                let rel = pt - center - pan;
                ((rel.x / (rect.width() * zoom) + 0.5).clamp(0.02, 0.98), (rel.y / (rect.height() * zoom) + 0.5).clamp(0.02, 0.98))
            };
            let painter = ui.painter_at(rect);
            paint_procedural_map(&painter, rect, app, &game_title, zoom, pan);
            painter.rect_filled(Rect::from_min_max(rect.min, rect.min + Vec2::new(rect.width(), 26.0)), 0.0, Color32::from_rgba_unmultiplied(8, 12, 20, 110));

            let mut pin_clicked = false;
            for (idx, pin) in pins.iter().enumerate() {
                let pos = to_screen(pin.x, pin.y);
                if !rect.contains(pos) {
                    continue;
                }
                let hit = Rect::from_center_size(pos, Vec2::splat(28.0));
                if ui.interact(hit, ui.id().with(("crox_map_pin", &pin.id)), egui::Sense::click()).clicked() {
                    app.selected_pin_id = Some(pin.id.clone());
                    pin_clicked = true;
                }
                let selected = app.selected_pin_id.as_deref() == Some(pin.id.as_str());
                if selected {
                    let matched = pin_matches(pin, app.map_search.trim());
                    let c = PIN_COLORS[idx % PIN_COLORS.len()];
                    if matched {
                        painter.circle_stroke(pos, 19.0, Stroke::new(1.0_f32, alpha(c, 120)));
                    }
                }
            }
            if !pin_clicked && app.map_add_mode && canvas_resp.clicked() {
                if let Some(pt) = canvas_resp.interact_pointer_pos() {
                    added_pin = Some(to_world(pt));
                }
            }
        });

        card(&mut cols[1], &p, |ui| {
            let query = app.map_search.trim().to_lowercase();
            let filtered: Vec<&MapPin> = pins.iter().filter(|pin| pin_matches(pin, &query)).collect();
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} ({})", tr(lang, "Marcadores", "Pins"), pins.len())).size(16.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !app.map_search.is_empty() && ui.small_button("✕").on_hover_text(tr(lang, "Limpiar búsqueda", "Clear search")).clicked() {
                        app.map_search.clear();
                    }
                });
            });
            ui.add(egui::TextEdit::singleline(&mut app.map_search).hint_text(tr(lang, "Buscar por nombre, categoría o notas…", "Search by name, category or notes…")).desired_width(f32::INFINITY));
            ui.add_space(4.0);
            ui.label(RichText::new(if query.is_empty() {
                format!("{} · {}", tr(lang, "Mostrando todos los marcadores", "Showing all pins"), game_title)
            } else {
                format!("{}: {} {}", tr(lang, "Coincidencias", "Matches"), filtered.len(), tr(lang, "de", "of"))
            }).size(11.0).color(col(p.text_muted)));
            ui.add_space(6.0);

            egui::ScrollArea::vertical().id_salt("crox_map_pin_list").max_height(210.0).show(ui, |ui| {
                if pins.is_empty() {
                    ui.label(RichText::new(tr(lang, "Aún no hay pines en este juego. Pulsa «+ Modo añadir pin» y haz clic en el mapa.", "No pins for this game yet. Enable '+ Add pin mode' and click the map.")).color(col(p.text_muted)));
                } else if filtered.is_empty() {
                    ui.label(RichText::new(format!("{} «{}».", tr(lang, "Sin resultados para", "No results for"), app.map_search.trim())).color(col(p.text_muted)));
                }
                for (idx, pin) in filtered.iter().enumerate() {
                    let sel = app.selected_pin_id.as_deref() == Some(pin.id.as_str());
                    let color = PIN_COLORS[pins.iter().position(|x| x.id == pin.id).unwrap_or(idx) % PIN_COLORS.len()];
                    let text = format!("● {}  ·  {}", pin.label, pin.category);
                    if ui.selectable_label(sel, RichText::new(text).color(color)).clicked() {
                        app.selected_pin_id = Some(pin.id.clone());
                    }
                }
            });
            ui.add_space(8.0);
            ui.separator();
            if let Some(sel_id) = app.selected_pin_id.clone() {
                if let Some(pin) = app.state.map_pins.iter_mut().find(|x| x.id == sel_id) {
                    let pin_x = pin.x;
                    let pin_y = pin.y;
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        badge(ui, &pin.category, col(p.accent_soft), col(p.accent));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button(tr(lang, "⌖ Centrar", "⌖ Center")).clicked() {
                                app.map_zoom = app.map_zoom.max(1.5);
                                app.map_center_pin = true;
                            }
                        });
                    });
                    ui.label(RichText::new(&pin.label).size(17.0).strong());
                    if ui.add(egui::TextEdit::multiline(&mut pin.notes).hint_text(tr(lang, "Notas del marcador…", "Pin notes…")).desired_rows(3).desired_width(f32::INFINITY)).changed() {
                        app.dirty = true;
                    }
                    ui.label(RichText::new(format!("Coord: ({:.2}, {:.2}) · {}", pin_x, pin_y, tr(lang, "se guarda en tu estado local", "stored in your local state"))).color(col(p.text_muted)).size(11.5));
                    if ui.button(tr(lang, "🗑 Eliminar pin", "🗑 Delete pin")).clicked() {
                        del_pin = Some(sel_id);
                    }
                }
            } else {
                ui.label(RichText::new(tr(lang, "Selecciona un marcador en el mapa o en la lista para editar sus notas.", "Select a pin on the map or list to edit its notes.")).color(col(p.text_muted)));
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
