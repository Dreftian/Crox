//! Consola Lua 5.4 integrada en Crox (1.9.0).
//! Usa el mismo sandbox de crox-process: sin os/io/package/debug/load/require.
use crox_core::i18n::tr;
use egui::{Align2, Color32, RichText, Vec2};
use crate::app::CroxApp;
use crate::ui::{accent_button, col, fid, FONT_BOLD, FONT_SEMI};

pub fn render(app: &mut CroxApp, ctx: &egui::Context) {
    if !app.show_lua_console { return; }
    let lang = app.lang();
    let p = app.palette();
    let info = app.runtime.info();
    let mut open = true;
    let mut run = false;
    let mut fill_sandbox = false;
    let mut fill_health = false;
    let mut clear_out = false;
    egui::Window::new("Crox · Scripts Lua 5.4")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(720.0, 620.0))
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label(RichText::new(tr(lang, "Motor de scripts aislado", "Sandboxed script engine")).font(fid(19.0, FONT_BOLD)).color(Color32::from_rgb(245, 247, 250)));
            ui.add_space(3.0);
            ui.label(RichText::new(tr(lang, "Lua 5.4 embebido. Sin acceso a archivos, red, procesos, os/io/package/debug/load/require. Tamaño máximo: 256 KB.", "Embedded Lua 5.4. No access to files, network, processes, os/io/package/debug/load/require. Size limit: 256 KB.")).font(fid(11.5, FONT_SEMI)).color(col(p.text_muted)));
            ui.add_space(7.0);
            let env = if let Some(i) = info.as_ref() {
                format!("{} · PID {} — crox.read_u32/read_u64/write_u32/write_u64(base/chain) y crox.log() disponibles. Las escrituras solo funcionan en el proceso conectado y se verifican al releer.", i.title, i.pid)
            } else {
                tr(lang, "Sin sesión de motor conectada: se ejecuta en modo sandbox puro (solo Lua, sin tabla crox).", "No engine session attached: runs in pure sandbox mode (Lua only, no crox table).").to_string()
            };
            ui.add(egui::Label::new(RichText::new(env).font(fid(11.0, FONT_SEMI)).color(if info.is_some() { col(p.success) } else { col(p.text_muted) })).wrap());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new(tr(lang, "Ejemplo sandbox", "Sandbox sample")).font(fid(11.0, FONT_SEMI))).fill(col(p.surface_alt)).corner_radius(egui::CornerRadius::same(8))).clicked() { fill_sandbox = true; }
                if ui.add(egui::Button::new(RichText::new(tr(lang, "Ejemplo: leer salud RE2", "Sample: read RE2 health")).font(fid(11.0, FONT_SEMI))).fill(col(p.surface_alt)).corner_radius(egui::CornerRadius::same(8))).clicked() { fill_health = true; }
            });
            ui.add_space(6.0);
            egui::ScrollArea::vertical().id_salt("crox_lua_src").max_height(210.0).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(&mut app.lua_source).code_editor().desired_rows(11).desired_width(f32::INFINITY).font(fid(12.5, FONT_SEMI)).text_color(Color32::from_rgb(225, 232, 240)));
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if accent_button(ui, &p, tr(lang, "▶  Ejecutar script", "▶  Run script"), Vec2::new(156.0, 32.0)) { run = true; }
                if ui.add(egui::Button::new(RichText::new(tr(lang, "Limpiar salida", "Clear output")).font(fid(11.5, FONT_SEMI))).fill(Color32::from_rgb(28, 31, 38)).corner_radius(egui::CornerRadius::same(8)).min_size(Vec2::new(110.0, 32.0))).clicked() { clear_out = true; }
                ui.label(RichText::new(tr(lang, "Límite: 3 s por ejecución (CROX_LUA_TIMEOUT_MS).", "Limit: 3 s per run (CROX_LUA_TIMEOUT_MS).")).font(fid(10.5, FONT_SEMI)).color(col(p.text_muted)));
            });
            ui.add_space(8.0);
            let out_color = if app.lua_last_ok { Color32::from_rgb(127, 236, 181) } else { Color32::from_rgb(255, 130, 130) };
            egui::Frame::new().fill(Color32::from_rgb(13, 15, 20)).corner_radius(egui::CornerRadius::same(10)).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
                ui.set_min_height(140.0);
                ui.set_min_width(680.0);
                ui.label(RichText::new(tr(lang, "Salida", "Output")).font(fid(10.5, FONT_BOLD)).color(col(p.text_muted)));
                ui.add_space(4.0);
                egui::ScrollArea::vertical().id_salt("crox_lua_out").max_height(160.0).show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(if app.lua_output.is_empty() { tr(lang, "Sin ejecuciones todavía.", "No runs yet.") } else { app.lua_output.as_str() }).font(fid(12.0, FONT_SEMI)).color(if app.lua_output.is_empty() { col(p.text_muted) } else { out_color })).wrap());
                });
            });
        });
    if fill_sandbox { app.lua_source = "-- Lua puro dentro del sandbox\nreturn 21 * 2".to_string(); }
    if fill_health { app.lua_source = "-- Lectura real de RE Revelations 2 v5.00 (no modifica valores)\nlocal hp1 = crox.read_u32({0x1167EAC, 0x20, 0x1A08})\nlocal hp2 = crox.read_u32({0x1167EAC, 0x24, 0x1A08})\ncrox.log(\"J1=\" .. hp1 .. \" J2=\" .. hp2)\nreturn \"Salud J1=\" .. hp1 .. \" / J2=\" .. hp2".to_string(); }
    if clear_out { app.lua_output.clear(); app.lua_last_ok = true; }
    if run {
        let src = app.lua_source.clone();
        let res = if let Some(i) = app.runtime.info() { app.lua.run_for_process(i.pid, i.steam_app_id, &src) } else { app.lua.eval(&src) };
        match res {
            Ok(out) => { app.lua_output = format!("OK · {out}"); app.lua_last_ok = true; app.notify(tr(lang, "Script Lua ejecutado correctamente.", "Lua script executed successfully."), false); }
            Err(err) => { app.lua_output = format!("ERROR · {err}"); app.lua_last_ok = false; }
        }
    }
    if !open { app.show_lua_console = false; }
}
