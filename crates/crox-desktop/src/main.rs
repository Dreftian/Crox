#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod art;
mod local_backend;
mod remote_server;
mod startup;
mod ui;

use app::CroxApp;

fn initial_window_size() -> [f32; 2] {
    let raw = std::env::var("CROX_WINDOW_SIZE").ok().or_else(|| {
        std::env::args().find_map(|a| a.strip_prefix("--size=").map(str::to_string))
    });
    raw.and_then(|s| {
        let (w, h) = s.split_once('x').or_else(|| s.split_once('X'))?;
        let w: f32 = w.parse().ok()?;
        let h: f32 = h.parse().ok()?;
        Some([w.clamp(360.0, 3840.0), h.clamp(480.0, 2160.0)])
    })
    .unwrap_or([1440.0, 825.0])
}

fn sanitize_saved_window_pos(pos: Option<[f32; 2]>) -> (Option<[f32; 2]>, bool) {
    let Some([x, y]) = pos else { return (None, false); };
    // Guard against minimized (-32000) or disconnected secondary monitor coordinates.
    if !x.is_finite() || !y.is_finite() || x < -40.0 || y < -40.0 || x > 3600.0 || y > 2000.0 {
        return (None, true);
    }
    (Some([x, y]), false)
}

fn main() -> eframe::Result<()> {
    // Default to Wand 12.82.0's 1440x825 window, but allow the shell to reflow down to compact widths.
    // CROX_WINDOW_SIZE=1024x700 (or --size=1024x700) is useful for QA captures at other sizes.
    let initial = initial_window_size();
    let saved = crox_core::storage::load_state();
    let (valid_pos, recovered) = sanitize_saved_window_pos(saved.settings.window_pos);
    if recovered {
        std::env::set_var("CROX_WINDOW_RECOVERED", "1");
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Crox")
        .with_inner_size(initial)
        .with_min_inner_size([440.0, 560.0])
        .with_decorations(false)
        .with_icon(build_icon());
    if let Some([x, y]) = valid_pos {
        viewport = viewport.with_position([x, y]);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };

    eframe::run_native(
        "Crox",
        options,
        Box::new(|cc| Ok(Box::new(CroxApp::new(cc)))),
    )
}

pub fn build_icon() -> egui::IconData {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let fx = x as f32 - 15.5;
            let fy = y as f32 - 15.5;
            let dist = fx.abs().max(fy.abs());
            let r = (fx * fx + fy * fy).sqrt();
            let ring = (r - 10.6).abs() < 2.2;
            let slash = (fx + fy).abs() < 2.0 && dist < 8.5;
            let dot = r < 2.8;
            if dist > 15.2 {
                rgba[idx + 3] = 0;
            } else if ring || slash || dot {
                rgba[idx] = 0xe7;
                rgba[idx + 1] = 0xff;
                rgba[idx + 2] = 0x0c;
                rgba[idx + 3] = 255;
            } else {
                rgba[idx] = 0x0d;
                rgba[idx + 1] = 0x0f;
                rgba[idx + 2] = 0x12;
                rgba[idx + 3] = 255;
            }
        }
    }
    egui::IconData { rgba, width: size as u32, height: size as u32 }
}
