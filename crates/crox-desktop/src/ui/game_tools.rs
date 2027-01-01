use egui::{Align2, Color32, CornerRadius, Margin, RichText, Stroke, Vec2};

use crox_core::i18n::tr;
use crox_core::model::CompatStatus;

use crate::app::{CroxApp, Route};
use crate::ui::{col, fid, FONT_BOLD, FONT_SEMI};

pub fn render(app: &mut CroxApp, ctx: &egui::Context) {
    let Route::Game(game_id) = app.route.clone() else {
        return;
    };
    if app.show_presets_modal {
        render_presets(app, ctx, &game_id);
    }
    if app.show_launch_options_modal {
        render_launch_options(app, ctx, &game_id);
    }
    if app.show_changelog_modal {
        render_changelog(app, ctx, &game_id);
    }
}

fn modal_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(col([28, 30, 35]))
        .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(28)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(18))
}

fn render_presets(app: &mut CroxApp, ctx: &egui::Context, game_id: &str) {
    let lang = app.lang();
    let Some(game) = app.state.find_game(game_id).cloned() else {
        app.show_presets_modal = false;
        return;
    };
    let mut open = app.show_presets_modal;
    let mut save_name: Option<String> = None;
    let mut apply_id: Option<String> = None;
    let mut delete_id: Option<String> = None;

    egui::Window::new(tr(lang, "Presets de mods", "Mod presets"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(480.0)
        .frame(modal_frame())
        .show(ctx, |ui| {
            ui.set_width(444.0);
            ui.label(RichText::new(&game.title).font(fid(14.0, FONT_BOLD)).color(Color32::WHITE));
            ui.label(
                RichText::new(tr(
                    lang,
                    "Guarda tu combinación actual de mods activos y valores numéricos para reactivarla en un clic.",
                    "Save your current enabled mods and numeric values to reapply them in one click.",
                ))
                .size(11.8)
                .color(col([186, 192, 202])),
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.preset_name_draft)
                        .desired_width(300.0)
                        .hint_text(tr(lang, "Ej. Solo QoL / Farm / Jefes", "e.g. QoL only / Farm / Bosses")),
                );
                if ui.button(tr(lang, "Guardar actual", "Save current")).clicked() {
                    let nm = app.preset_name_draft.trim().to_string();
                    if !nm.is_empty() {
                        save_name = Some(nm);
                    }
                }
            });
            ui.add_space(12.0);
            if game.presets.is_empty() {
                ui.label(RichText::new(tr(lang, "Aún no tienes presets guardados para este juego.", "No presets saved for this game yet.")).size(12.0).color(col([150, 156, 168])));
            } else {
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 6.0);
                    for preset in &game.presets {
                        egui::Frame::new()
                            .fill(col([38, 41, 48]))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(&preset.name).font(fid(13.0, FONT_BOLD)).color(Color32::WHITE));
                                        ui.label(
                                            RichText::new(format!(
                                                "{} {} · {} {}",
                                                preset.enabled_mod_ids.len(),
                                                tr(lang, "activos", "enabled"),
                                                preset.numeric_values.len(),
                                                tr(lang, "valores", "values"),
                                            ))
                                            .size(11.0)
                                            .color(col([168, 174, 184])),
                                        );
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.button(tr(lang, "Eliminar", "Delete")).clicked() {
                                            delete_id = Some(preset.id.clone());
                                        }
                                        if ui.button(tr(lang, "Aplicar", "Apply")).clicked() {
                                            apply_id = Some(preset.id.clone());
                                        }
                                    });
                                });
                            });
                    }
                });
            }
        });

    app.show_presets_modal = open;
    if let Some(name) = save_name {
        app.save_mod_preset(game_id, &name);
    }
    if let Some(pid) = apply_id {
        app.apply_mod_preset(game_id, &pid);
    }
    if let Some(pid) = delete_id {
        app.delete_mod_preset(game_id, &pid);
    }
}

fn render_launch_options(app: &mut CroxApp, ctx: &egui::Context, game_id: &str) {
    let lang = app.lang();
    let Some(game) = app.state.find_game(game_id).cloned() else {
        app.show_launch_options_modal = false;
        return;
    };
    let mut open = app.show_launch_options_modal;
    let mut close_btn = false;
    let mut save = false;
    let mut clear_args = false;

    egui::Window::new(tr(lang, "Opciones de lanzamiento", "Launch options"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(520.0)
        .frame(modal_frame())
        .show(ctx, |ui| {
            ui.set_width(484.0);
            ui.label(RichText::new(&game.title).font(fid(14.0, FONT_BOLD)).color(Color32::WHITE));
            ui.add_space(6.0);
            ui.label(RichText::new(tr(lang, "Argumentos CLI (como en Steam):", "CLI arguments (like Steam):")).font(fid(12.2, FONT_SEMI)).color(col([220, 224, 232])));
            ui.add(
                egui::TextEdit::singleline(&mut app.launch_args_draft)
                    .desired_width(480.0)
                    .hint_text("-dx12 -skipintro -windowed"),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for preset_arg in ["-dx12", "-dx11", "-vulkan", "-windowed"] {
                    if ui.small_button(preset_arg).clicked() {
                        if !app.launch_args_draft.split_whitespace().any(|t| t == preset_arg) {
                            if !app.launch_args_draft.trim().is_empty() { app.launch_args_draft.push(' '); }
                            app.launch_args_draft.push_str(preset_arg);
                        }
                    }
                }
                if ui.small_button(tr(lang, "Limpiar", "Clear")).clicked() {
                    clear_args = true;
                }
            });
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(RichText::new(tr(lang, "Ejecutable manual (.exe) — opcional", "Manual executable (.exe) — optional")).font(fid(12.2, FONT_SEMI)).color(col([220, 224, 232])));
            ui.add(
                egui::TextEdit::singleline(&mut app.custom_exe_draft)
                    .desired_width(480.0)
                    .hint_text(r"C:\Games\MiJuego\Game.exe"),
            );
            ui.label(
                RichText::new(tr(
                    lang,
                    "Nota: usar un .exe de GOG/Epic/otra build puede tener offsets de memoria distintos al perfil de Steam.",
                    "Note: using an .exe from GOG/Epic/another build may have different memory offsets than the Steam profile.",
                ))
                .size(11.0)
                .color(col([230, 188, 92])),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button(tr(lang, "Guardar", "Save")).clicked() {
                    save = true;
                }
                if ui.button(tr(lang, "Cancelar", "Cancel")).clicked() {
                    close_btn = true;
                }
            });
        });

    app.show_launch_options_modal = open && !close_btn;
    if clear_args {
        app.launch_args_draft.clear();
    }
    if save {
        let args = app.launch_args_draft.clone();
        let exe = app.custom_exe_draft.clone();
        app.save_launch_args(game_id, &args);
        app.set_game_custom_exe(game_id, &exe);
        app.show_launch_options_modal = false;
    }
}

fn render_changelog(app: &mut CroxApp, ctx: &egui::Context, game_id: &str) {
    let lang = app.lang();
    let Some(game) = app.state.find_game(game_id).cloned() else {
        app.show_changelog_modal = false;
        return;
    };
    let status = game.effective_compat_status();
    let (status_col, badge) = compat_visuals(status, lang);
    let mut open = app.show_changelog_modal;
    let mut close_btn = false;
    let mut copy_issue = false;

    egui::Window::new(tr(lang, "Compatibilidad y cambios", "Compatibility & changelog"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(520.0)
        .frame(modal_frame())
        .show(ctx, |ui| {
            ui.set_width(484.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(&game.title).font(fid(14.5, FONT_BOLD)).color(Color32::WHITE));
                ui.label(RichText::new(format!("·  {badge}")).font(fid(12.2, FONT_BOLD)).color(status_col));
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{} · {} {} · {}: {}",
                    game.store_badge(),
                    tr(lang, "Versión:", "Version:"),
                    game.version,
                    tr(lang, "Build esperada", "Expected build"),
                    game.expected_build_id.as_deref().unwrap_or("—"),
                ))
                .size(11.6)
                .color(col([178, 184, 196])),
            );
            let note = tr(lang, &game.compat_note_es, &game.compat_note_en);
            if !note.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(note).size(12.0).color(col([220, 224, 232])));
            }
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(RichText::new(tr(lang, "HISTORIAL DE CAMBIOS", "CHANGELOG")).font(fid(11.4, FONT_BOLD)).color(col([170, 176, 186])));
            ui.add_space(4.0);
            if game.changelog.is_empty() {
                ui.label(RichText::new(tr(lang, "Sin entradas registradas para este título.", "No changelog entries recorded for this title.")).size(12.0).color(col([150, 156, 168])));
            } else {
                egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
                    for entry in &game.changelog {
                        egui::Frame::new()
                            .fill(col([38, 41, 48]))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("v{}", entry.version)).font(fid(12.2, FONT_BOLD)).color(col([231, 255, 12])));
                                    ui.label(RichText::new(&entry.date).size(11.0).color(col([152, 158, 170])));
                                });
                                ui.label(RichText::new(tr(lang, &entry.summary_es, &entry.summary_en)).size(11.8).color(col([215, 220, 228])));
                            });
                        ui.add_space(4.0);
                    }
                });
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(tr(lang, "Copiar reporte de actualización", "Copy update report")).clicked() {
                    copy_issue = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr(lang, "Cerrar", "Close")).clicked() {
                        close_btn = true;
                    }
                });
            });
        });

    app.show_changelog_modal = open && !close_btn;
    if copy_issue {
        app.copy_issue_report(ctx, game_id);
    }
}

pub fn compat_visuals(status: CompatStatus, lang: crox_core::model::Language) -> (Color32, &'static str) {
    let col_rgb = match status {
        CompatStatus::Verified => col([61, 220, 132]),
        CompatStatus::CatalogOnly => col([168, 178, 194]),
        CompatStatus::RequiresUpdate => col([255, 194, 32]),
        CompatStatus::Retired => col([220, 120, 120]),
        CompatStatus::AntiCheatBlocked => col([255, 110, 96]),
    };
    (col_rgb, status.label(lang))
}
