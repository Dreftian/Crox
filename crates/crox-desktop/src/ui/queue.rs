use crox_core::i18n::tr;
use egui::{RichText, Vec2};

use crate::app::CroxApp;
use crate::ui::{accent_button, badge, card, col, section_title};

pub fn render(app: &mut CroxApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let lang = app.lang();

    ui.horizontal(|ui| {
        section_title(
            ui,
            &p,
            tr(lang, "Cola / Próximos lanzamientos", "Upcoming Queue"),
            Some(tr(lang, "Equivalente al módulo queue / boost_button de Wand.", "Equivalent to Wand's queue / boost_button module.")),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            badge(ui, &format!("⚡ {} Boosts", app.state.boost_balance), col(p.accent_soft), col(p.accent));
        });
    });

    let mut boosted_idx: Option<usize> = None;
    for (idx, item) in app.state.queue.iter().enumerate() {
        card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                badge(ui, &format!("#{}", item.position), col(p.surface_alt), col(p.accent));
                ui.vertical(|ui| {
                    ui.label(RichText::new(&item.title).size(15.0).strong());
                    let k = tr(lang, &item.kind_es, &item.kind_en);
                    ui.label(RichText::new(format!("{} · {} · {}", item.platform, k, item.creator)).color(col(p.text_muted)).size(12.0));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if accent_button(ui, &p, tr(lang, "⚡ Boost", "⚡ Boost"), Vec2::new(96.0, 28.0)) {
                        boosted_idx = Some(idx);
                    }
                    ui.label(RichText::new(format!("{} boosts", item.boosts)).color(col(p.text_muted)).size(12.0));
                });
            });
        });
        ui.add_space(6.0);
    }

    if let Some(i) = boosted_idx {
        if app.state.boost_balance > 0 {
            app.state.boost_balance -= 1;
            app.state.queue[i].boosts += 1;
            let title = app.state.queue[i].title.clone();
            app.mark_dirty();
            app.notify(format!("Boost aplicado a {title}"), false);
        } else {
            app.notify(tr(lang, "No quedan boosts disponibles.", "No boosts remaining."), true);
        }
    }

    ui.add_space(8.0);
    if ui.button(tr(lang, "Recargar +3 Boosts (demo)", "Refill +3 Boosts (demo)")).clicked() {
        app.state.boost_balance += 3;
        app.mark_dirty();
    }
}