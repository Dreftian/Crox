use egui::{Align2, Color32, CornerRadius, Margin, RichText, Sense, Stroke, Vec2};

use crox_core::i18n::tr;
use crox_process::{run_environment_diagnostics, CheckStatus, DiagnosticsInput};

use crate::app::CroxApp;
use crate::ui::{col, fid, FONT_BOLD, FONT_SEMI};

pub fn render(app: &mut CroxApp, ctx: &egui::Context) {
    if !app.show_diagnostics_modal {
        return;
    }
    let lang = app.lang();
    let mut open = app.show_diagnostics_modal;
    let mut close_btn = false;
    let mut copy_report = false;
    let mut rescan = false;

    let connected_label = app.runtime.info().map(|info| {
        format!("{} (PID {} · {} · {}/{} mods)", info.title, info.pid, info.build_label, info.active_mods, info.verified_mods)
    });
    let input = DiagnosticsInput {
        steam_count: app.state.games.iter().filter(|g| g.steam_app_id.is_some()).count(),
        epic_count: app.state.games.iter().filter(|g| g.external_id.as_deref().map(|s| s.starts_with("epic:")).unwrap_or(false)).count(),
        gog_count: app.gog_count,
        xbox_count: app.xbox_count,
        probe: &app.hardware_probe,
        processes: &app.processes,
        connected_label,
        window_offscreen_recovered: app.window_offscreen_recovered,
    };
    let checks = run_environment_diagnostics(&input);

    egui::Window::new(tr(lang, "Diagnóstico de entorno", "Environment diagnostics"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(600.0)
        .frame(
            egui::Frame::new()
                .fill(col([28, 30, 35]))
                .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(28)))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::same(18)),
        )
        .show(ctx, |ui| {
            ui.set_width(564.0);
            ui.label(
                RichText::new(tr(
                    lang,
                    "Comprobaciones en solo lectura para detectar bloqueos de loopback/AdGuard, antivirus, tiendas y estado del motor real.",
                    "Read-only checks for loopback/AdGuard blocking, antivirus, storefronts, and live engine status.",
                ))
                .size(12.2)
                .color(col([190, 196, 206])),
            );
            ui.add_space(10.0);

            egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                for check in &checks {
                    let (dot_col, badge_txt) = match check.status {
                        CheckStatus::Ok => (col([61, 220, 132]), "OK"),
                        CheckStatus::Warn => (col([255, 194, 32]), tr(lang, "AVISO", "WARN")),
                        CheckStatus::Fail => (col([255, 92, 92]), tr(lang, "ERROR", "FAIL")),
                    };
                    egui::Frame::new()
                        .fill(col([36, 39, 46]))
                        .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(16)))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(12, 10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
                                ui.painter().circle_filled(r.center(), 4.5, dot_col);
                                ui.label(RichText::new(tr(lang, &check.title_es, &check.title_en)).font(fid(13.0, FONT_BOLD)).color(Color32::WHITE));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(badge_txt).font(fid(10.5, FONT_BOLD)).color(dot_col));
                                });
                            });
                            ui.add_space(2.0);
                            ui.label(RichText::new(tr(lang, &check.detail_es, &check.detail_en)).font(fid(11.8, FONT_SEMI)).color(col([210, 214, 222])));
                            let hint = tr(lang, &check.hint_es, &check.hint_en);
                            if !hint.is_empty() {
                                ui.add_space(2.0);
                                ui.label(RichText::new(hint).size(11.2).color(col([160, 174, 194])));
                            }
                        });
                }
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button(tr(lang, "Re-escanear bibliotecas", "Rescan libraries")).clicked() {
                    rescan = true;
                }
                if ui.button(tr(lang, "Copiar informe", "Copy report")).clicked() {
                    copy_report = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr(lang, "Cerrar", "Close")).clicked() {
                        close_btn = true;
                    }
                });
            });
        });

    app.show_diagnostics_modal = open && !close_btn;
    if rescan {
        app.rescan_steam();
    }
    if copy_report {
        let mut lines = vec![format!("Crox {} · Diagnóstico de entorno", env!("CARGO_PKG_VERSION"))];
        for c in &checks {
            let tag = match c.status { CheckStatus::Ok => "OK", CheckStatus::Warn => "WARN", CheckStatus::Fail => "FAIL" };
            lines.push(format!("[{tag}] {}: {}", c.title_es, c.detail_es));
            if !c.hint_es.is_empty() { lines.push(format!("   Sugerencia: {}", c.hint_es)); }
        }
        ctx.copy_text(lines.join("\n"));
        app.notify(tr(lang, "Informe de diagnóstico copiado al portapapeles.", "Diagnostics report copied to clipboard."), false);
    }
}
