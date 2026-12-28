use serde::{Deserialize, Serialize};

/// All 13 exact themes extracted from Wand 12.82.0 `overlay-65e972d9.bundle.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WandTheme {
    #[default]
    Ultrabeam,  // default (#e7ff0c on #0d0f12 / #131417)
    Nightshade, // [data-theme=nightshade]
    Crimson,    // [data-theme=crimson]
    Forest,     // [data-theme=forest]
    Ocean,      // [data-theme=ocean]
    Plum,       // [data-theme=plum]
    Sepia,      // [data-theme=sepia]
    Slate,      // [data-theme=slate]
    Teal,       // [data-theme=teal]
    Rose,       // [data-theme=rose]
    Mono,       // [data-theme=mono]
    Sunset,     // [data-theme=sunset]
    Light,      // [data-theme=light]
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub name: &'static str,
    pub canvas: [u8; 3],
    pub surface: [u8; 3],
    pub surface_alt: [u8; 3],
    pub surface_hover: [u8; 3],
    pub border: [u8; 3],
    pub accent: [u8; 3],
    pub accent_soft: [u8; 3],
    pub accent_text: [u8; 3],
    pub text_primary: [u8; 3],
    pub text_muted: [u8; 3],
    pub success: [u8; 3],
    pub warning: [u8; 3],
    pub danger: [u8; 3],
    pub cyan: [u8; 3],
    pub is_light: bool,
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t).clamp(0.0, 255.0) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t).clamp(0.0, 255.0) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t).clamp(0.0, 255.0) as u8,
    ]
}

fn dark_palette(name: &'static str, canvas: [u8; 3], raised: [u8; 3], accent: [u8; 3], accent_fg: [u8; 3]) -> ThemePalette {
    ThemePalette {
        name,
        canvas,
        surface: raised,
        surface_alt: mix(raised, [255, 255, 255], 0.045),
        surface_hover: mix(raised, [255, 255, 255], 0.095),
        border: mix(raised, [255, 255, 255], 0.14),
        accent,
        accent_soft: mix(raised, accent, 0.18),
        accent_text: accent_fg,
        text_primary: [240, 245, 245],
        text_muted: mix(raised, [200, 210, 224], 0.62),
        success: [31, 197, 58],
        warning: [255, 137, 50],
        danger: [239, 68, 68],
        cyan: [0, 199, 242],
        is_light: false,
    }
}

impl WandTheme {
    pub const ALL: [WandTheme; 13] = [
        WandTheme::Ultrabeam,
        WandTheme::Nightshade,
        WandTheme::Crimson,
        WandTheme::Forest,
        WandTheme::Ocean,
        WandTheme::Plum,
        WandTheme::Sepia,
        WandTheme::Slate,
        WandTheme::Teal,
        WandTheme::Rose,
        WandTheme::Mono,
        WandTheme::Sunset,
        WandTheme::Light,
    ];

    pub fn palette(self) -> ThemePalette {
        match self {
            WandTheme::Ultrabeam => ThemePalette {
                name: "Ultrabeam",
                canvas: [29, 32, 37],
                surface: [35, 38, 43],
                surface_alt: [43, 47, 54],
                surface_hover: [54, 59, 67],
                border: [62, 67, 75],
                accent: [0xe7, 0xff, 0x0c],
                accent_soft: [47, 52, 35],
                accent_text: [13, 15, 18],
                text_primary: [245, 247, 250],
                text_muted: [165, 170, 178],
                success: [31, 197, 58],
                warning: [255, 137, 50],
                danger: [239, 68, 68],
                cyan: [57, 215, 217],
                is_light: false,
            },
            WandTheme::Nightshade => dark_palette("Nightshade", [0x14, 0x10, 0x29], [0x1e, 0x18, 0x40], [0x94, 0x55, 0xfd], [0xf6, 0xf2, 0xff]),
            WandTheme::Crimson => dark_palette("Crimson", [0x1a, 0x0e, 0x10], [0x2a, 0x15, 0x18], [0xff, 0x5a, 0x4d], [0x1a, 0x0e, 0x10]),
            WandTheme::Forest => dark_palette("Forest", [0x0e, 0x17, 0x10], [0x18, 0x2a, 0x1c], [0x7c, 0xff, 0x6b], [0x0e, 0x17, 0x10]),
            WandTheme::Ocean => dark_palette("Ocean", [0x0a, 0x13, 0x20], [0x12, 0x24, 0x38], [0x38, 0xb6, 0xff], [0x0a, 0x13, 0x20]),
            WandTheme::Plum => dark_palette("Plum", [0x18, 0x10, 0x1e], [0x27, 0x18, 0x33], [0xd9, 0x6b, 0xff], [0x18, 0x10, 0x1e]),
            WandTheme::Sepia => dark_palette("Sepia", [0x18, 0x14, 0x10], [0x29, 0x22, 0x1a], [0xff, 0xc0, 0x4d], [0x18, 0x14, 0x10]),
            WandTheme::Slate => dark_palette("Slate", [0x10, 0x14, 0x1a], [0x1c, 0x25, 0x30], [0x8a, 0xb4, 0xff], [0x10, 0x14, 0x1a]),
            WandTheme::Teal => dark_palette("Teal", [0x08, 0x19, 0x1a], [0x11, 0x30, 0x2f], [0x2f, 0xe0, 0xc0], [0x08, 0x19, 0x1a]),
            WandTheme::Rose => dark_palette("Rose", [0x1c, 0x10, 0x14], [0x2c, 0x1a, 0x20], [0xff, 0x8f, 0xa3], [0x1c, 0x10, 0x14]),
            WandTheme::Mono => dark_palette("Mono", [0x0d, 0x0d, 0x0d], [0x1a, 0x1a, 0x1a], [0xe6, 0xe6, 0xe6], [0x0d, 0x0d, 0x0d]),
            WandTheme::Sunset => dark_palette("Sunset", [0x1a, 0x0f, 0x14], [0x2b, 0x18, 0x20], [0xff, 0x7a, 0x3c], [0x1a, 0x0f, 0x14]),
            WandTheme::Light => ThemePalette {
                name: "Light",
                canvas: [0xf0, 0xf5, 0xf5],
                surface: [0xff, 0xff, 0xff],
                surface_alt: [0xe6, 0xec, 0xee],
                surface_hover: [0xd9, 0xe2, 0xe5],
                border: [0xc6, 0xd0, 0xd5],
                accent: [0x13, 0x82, 0x26],
                accent_soft: [0xdc, 0xf4, 0xe0],
                accent_text: [0xff, 0xff, 0xff],
                text_primary: [0x11, 0x15, 0x1a],
                text_muted: [0x58, 0x64, 0x72],
                success: [0x14, 0xa5, 0x2b],
                warning: [0xcc, 0x35, 0x02],
                danger: [0xd9, 0x26, 0x26],
                cyan: [0x00, 0x82, 0xa6],
                is_light: true,
            },
        }
    }
}
