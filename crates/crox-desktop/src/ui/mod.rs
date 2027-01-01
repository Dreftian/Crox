pub mod architecture;
pub mod clips;
pub mod diagnostics;
pub mod game_detail;
pub mod game_tools;
pub mod home;
pub mod library;
pub mod lua_console;
pub mod maps;
pub mod overlay;
pub mod processes;
pub mod queue;
pub mod pro;
pub mod settings;
pub mod sidebar;
pub mod splash;
pub mod topbar;

use std::sync::Arc;

use crox_core::theme::ThemePalette;
use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Galley, Margin,
    Painter, Pos2, Rect, RichText, Stroke, Ui, Vec2,
};

pub const FONT_UI: &str = "crox_ui";
pub const FONT_SEMI: &str = "crox_semi";
pub const FONT_BOLD: &str = "crox_bold";
pub const FONT_EXTRA: &str = "crox_extra";
pub const FONT_BLACK: &str = "crox_black";
pub const FONT_LOGO: &str = "crox_logo";
pub const FONT_BLACK_ITALIC: &str = "crox_black_italic";

/// Registers the Inter family and General Sans (the same open-source faces Wand ships)
/// embedded into the executable, with egui's defaults kept as glyph fallback.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(FONT_UI.to_owned(), Arc::new(FontData::from_static(include_bytes!("../../../../assets/fonts/Inter-Regular.ttf"))));
    fonts.font_data.insert(FONT_SEMI.to_owned(), Arc::new(FontData::from_static(include_bytes!("../../../../assets/fonts/Inter-SemiBold.ttf"))));
    fonts.font_data.insert(FONT_BOLD.to_owned(), Arc::new(FontData::from_static(include_bytes!("../../../../assets/fonts/Inter-Bold.ttf"))));
    fonts.font_data.insert(FONT_EXTRA.to_owned(), Arc::new(FontData::from_static(include_bytes!("../../../../assets/fonts/Inter-ExtraBold.ttf"))));
    fonts.font_data.insert(FONT_BLACK.to_owned(), Arc::new(FontData::from_static(include_bytes!("../../../../assets/fonts/Inter-Black.ttf"))));
    fonts.font_data.insert(FONT_BLACK_ITALIC.to_owned(), Arc::new(FontData::from_static(include_bytes!("../../../../assets/fonts/Inter-Black.ttf"))));
    fonts.font_data.insert(FONT_LOGO.to_owned(), Arc::new(FontData::from_static(include_bytes!("../../../../assets/fonts/GeneralSans-Bold.ttf"))));
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let make_family = |primary: &str| -> Vec<String> {
        let mut list = Vec::with_capacity(fallback.len() + 1);
        list.push(primary.to_owned());
        list.extend(fallback.iter().cloned());
        list
    };
    fonts.families.insert(FontFamily::Proportional, make_family(FONT_UI));
    for name in [FONT_UI, FONT_SEMI, FONT_BOLD, FONT_EXTRA, FONT_BLACK, FONT_BLACK_ITALIC, FONT_LOGO] {
        fonts.families.insert(fam(name), make_family(name));
    }
    ctx.set_fonts(fonts);
}

pub fn fam(name: &str) -> FontFamily {
    FontFamily::Name(name.into())
}

pub fn fid(size: f32, name: &str) -> FontId {
    FontId::new(size, fam(name))
}

/// Breakpoints used across the whole Crox shell (measured in logical pixels).
/// At the reference size (1440×825) every metric resolves to the original Wand geometry.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct LayoutProfile {
    pub width: f32,
    pub height: f32,
    pub sidebar_w: f32,
    pub margin_x: f32,
    pub compact: bool,
    /// Show the complete right-hand icon cluster (help, news, clock, status pill).
    pub full_right: bool,
}

pub fn layout_profile(width: f32, height: f32) -> LayoutProfile {
    let compact = width < 1080.0;
    LayoutProfile {
        width,
        height,
        sidebar_w: if compact { 76.0 } else if width < 1320.0 { 224.0 } else { 260.0 },
        margin_x: if compact { 16.0 } else if width < 1320.0 { 21.0 } else { 25.0 },
        compact,
        full_right: width >= 1320.0,
    }
}

/// Lays out text clipped to max_width with an ellipsis, matching Wand's sidebar truncation.
pub fn truncated_galley(painter: &Painter, text: &str, font: FontId, color: Color32, max_width: f32) -> Arc<Galley> {
    let full = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    if full.size().x <= max_width {
        return full;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut end = chars.len();
    loop {
        end = end.saturating_sub(1);
        let candidate = format!("{}…", chars[..end].iter().collect::<String>());
        let g = painter.layout_no_wrap(candidate, font.clone(), color);
        if g.size().x <= max_width || end == 0 {
            return g;
        }
    }
}

pub fn col(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

/// Shared motion primitives. Every call takes the user's "Efectos y animaciones"
/// / "Reducir movimiento" preference into account, so duration is zero when
/// motion is disabled and the result is still deterministic.
pub fn ease_out_cubic(t: f32) -> f32 { 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3) }

pub fn hover_progress(ctx: &egui::Context, id: egui::Id, hovered: bool, motion: bool) -> f32 {
    ctx.animate_bool_with_time(id, hovered, if motion { 0.16 } else { 0.0 })
}

/// Subtle Wand-like card hover: lifts a few pixels toward the cursor and
/// scales about the centre while keeping the hit rectangle untouched.
pub fn hover_rect(rect: Rect, t: f32, lift: f32, grow: f32) -> Rect {
    let e = ease_out_cubic(t);
    let size = rect.size() * (1.0 + grow * e);
    Rect::from_center_size(Pos2::new(rect.center().x, rect.center().y - lift * e), size)
}

pub fn card<R>(ui: &mut Ui, p: &ThemePalette, add_contents: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::new()
        .fill(col(p.surface))
        .stroke(Stroke::new(1.0_f32, col(p.border)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(14))
        .show(ui, add_contents)
}

pub fn badge(ui: &mut Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(fg).size(11.0).strong());
        });
}

pub fn accent_button(ui: &mut Ui, p: &ThemePalette, label: &str, min_size: Vec2) -> bool {
    let btn = egui::Button::new(RichText::new(label).color(col(p.accent_text)).strong().size(13.0))
        .fill(col(p.accent))
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(6))
        .min_size(min_size);
    ui.add(btn).clicked()
}

pub fn toggle_switch(ui: &mut Ui, p: &ThemePalette, on: &mut bool) -> bool {
    let desired_size = Vec2::new(40.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
    let bg = if *on { col(p.accent) } else { col(p.surface_alt) };
    let stroke = if *on { Stroke::NONE } else { Stroke::new(1.0_f32, col(p.border)) };
    let radius = rect.height() / 2.0;
    ui.painter().rect(rect, radius, bg, stroke, egui::StrokeKind::Inside);
    let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
    let center = egui::pos2(circle_x, rect.center().y);
    let knob = if *on { col(p.accent_text) } else { col(p.text_muted) };
    ui.painter().circle_filled(center, radius - 3.5, knob);
    response.changed()
}

pub fn section_title(ui: &mut Ui, p: &ThemePalette, title: &str, subtitle: Option<&str>) {
    ui.label(RichText::new(title).color(col(p.text_primary)).size(22.0).strong());
    if let Some(sub) = subtitle {
        ui.label(RichText::new(sub).color(col(p.text_muted)).size(13.0));
    }
    ui.add_space(6.0);
}
