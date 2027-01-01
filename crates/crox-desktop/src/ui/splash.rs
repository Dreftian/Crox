//! Pantalla de carga original de Crox: cielo aurora, wordmark CROX, lema y spinner animado.
//! Se muestra al arrancar durante ~1,4 s (CROX_SKIP_SPLASH=1 la omite; CROX_SPLASH_MS la alarga).
use std::f32::consts::TAU;

use crox_core::i18n::tr;
use egui::{Align2, Color32, CornerRadius, Frame, Pos2, Stroke, Vec2};

use crate::app::CroxApp;
use crate::ui::{fid, FONT_BOLD, FONT_BLACK, FONT_SEMI};

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    )
}

pub fn render(app: &mut CroxApp, ctx: &egui::Context) {
    let elapsed = app.splash_started.elapsed().as_secs_f32();
    let total = std::env::var("CROX_SPLASH_MS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(1400) as f32 / 1000.0;
    let lang = app.lang();
    egui::CentralPanel::default()
        .frame(Frame::new().fill(Color32::from_rgb(17, 10, 34)))
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            let painter = ui.painter();
            let w = rect.width();
            let h = rect.height();
            // Cielo degradado: violeta profundo → azul → magenta cálido.
            let bands = 56;
            for i in 0..bands {
                let t = i as f32 / (bands - 1) as f32;
                let c = if t < 0.5 { mix([17, 10, 36], [30, 42, 108], t * 2.0) } else { mix([30, 42, 108], [96, 22, 86], (t - 0.5) * 2.0) };
                let y0 = rect.top() + h * t;
                painter.rect_filled(egui::Rect::from_min_max(Pos2::new(rect.left(), y0), Pos2::new(rect.right(), y0 + h / bands as f32 + 1.0)), 0.0, c);
            }
            // Auroras suaves en movimiento.
            for i in 0..7 {
                let fi = i as f32;
                let speed = 0.22 + fi * 0.035;
                let cx = rect.left() + w * (0.14 + 0.12 * fi) + (elapsed * speed * 34.0 + fi * 37.0).sin() * w * 0.06;
                let cy = rect.top() + h * (0.18 + 0.11 * (fi * 1.7).sin().abs()) + (elapsed * 0.35 + fi).cos() * h * 0.08;
                let radius = w.min(h) * (0.20 + 0.035 * (fi % 3.0));
                let col = match i % 4 {
                    0 => Color32::from_rgba_unmultiplied(92, 72, 255, 46),
                    1 => Color32::from_rgba_unmultiplied(255, 62, 160, 38),
                    2 => Color32::from_rgba_unmultiplied(52, 158, 255, 42),
                    _ => Color32::from_rgba_unmultiplied(182, 84, 255, 36),
                };
                painter.circle_filled(Pos2::new(cx, cy), radius, col);
                painter.circle_filled(Pos2::new(cx, cy), radius * 0.62, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 24));
            }
            // Línea de horizonte tenue con partículas.
            painter.line_segment([Pos2::new(rect.left(), rect.top() + h * 0.64), Pos2::new(rect.right(), rect.top() + h * 0.64)], Stroke::new(1.0_f32, Color32::from_white_alpha(10)));
            for i in 0..42 {
                let fi = i as f32;
                let x = rect.left() + w * (0.05 + ((fi * 0.6180339) % 1.0) * 0.9) + (elapsed * 0.18 + fi).sin() * 10.0;
                let y = rect.top() + h * (0.12 + ((fi * 0.73 + 0.17) % 1.0) * 0.76) + (elapsed * 0.3 + fi * 0.6).cos() * 8.0;
                let a = (70.0 + 110.0 * (elapsed * 1.3 + fi).sin().abs()) as u8;
                painter.circle_filled(Pos2::new(x, y), 1.2 + (fi % 2.0) * 0.8, Color32::from_white_alpha(a));
            }
            // Wordmark CROX (activo propio) o texto de respaldo.
            let center_x = rect.center().x;
            let logo_size = Vec2::new((w * 0.18).clamp(170.0, 250.0), (w * 0.18).clamp(170.0, 250.0) * 218.0 / 1450.0);
            let logo_rect = egui::Rect::from_center_size(Pos2::new(center_x, rect.top() + h * 0.43), logo_size);
            if let Some(tid) = app.art.logo.as_ref().map(|t| t.id()) {
                painter.image(tid, logo_rect, egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            } else {
                painter.text(logo_rect.center(), Align2::CENTER_CENTER, "CROX", fid(44.0, FONT_BLACK), Color32::WHITE);
            }
            // Lema principal.
            let tagline = tr(lang, "Tu juego, tus reglas.", "Your game, your rules.");
            painter.text(Pos2::new(center_x, rect.top() + h * 0.56), Align2::CENTER_CENTER, tagline, fid((w * 0.022).clamp(22.0, 32.0), FONT_BOLD), Color32::from_rgb(246, 245, 255));
            // Spinner de puntos en arco.
            let cy = rect.top() + h * 0.665;
            let dots = 11;
            for i in 0..dots {
                let t = i as f32 / dots as f32;
                let ang = TAU * t + elapsed * 2.6;
                let p = Pos2::new(center_x + ang.cos() * 17.0, cy + ang.sin() * 17.0);
                let a = (40.0 + 215.0 * (1.0 - t)) as u8;
                painter.circle_filled(p, if t > 0.72 { 2.8 } else { 2.1 }, Color32::from_rgba_unmultiplied(220, 205, 255, a));
            }
            let dots_color = Color32::from_rgb(136, 122, 170);
            painter.text(Pos2::new(center_x, cy + 36.0), Align2::CENTER_CENTER, tr(lang, "Cargando...", "Loading..."), fid(12.0, FONT_SEMI), dots_color);
            let ver = format!("CROX {}  ·  Rust + egui  ·  Windows x64", env!("CARGO_PKG_VERSION"));
            painter.text(Pos2::new(center_x, rect.bottom() - 30.0), Align2::CENTER_CENTER, ver, fid(10.5, FONT_SEMI), Color32::from_white_alpha(100));
            // Barra de progreso fina y desvanecido final.
            let p = ((elapsed / total.max(0.2)) * 100.0).clamp(0.0, 100.0);
            let bar_w = (w * 0.16).clamp(160.0, 240.0);
            let bar_rect = egui::Rect::from_center_size(Pos2::new(center_x, cy + 60.0), Vec2::new(bar_w, 3.0));
            painter.rect_filled(bar_rect, CornerRadius::same(2), Color32::from_white_alpha(28));
            let fill = egui::Rect::from_min_size(bar_rect.min, Vec2::new(bar_w * p / 100.0, 3.0));
            painter.rect_filled(fill, CornerRadius::same(2), Color32::from_rgb(210, 188, 255));
            let remain = total - elapsed;
            if remain < 0.28 {
                let a = ((1.0 - remain / 0.28).clamp(0.0, 1.0) * 255.0) as u8;
                painter.rect_filled(rect, 0.0, Color32::from_black_alpha(a));
            }
        });
}
