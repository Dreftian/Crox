use std::collections::HashMap;

use egui::{ColorImage, Context, TextureHandle, TextureId, TextureOptions};

/// Embedded official Steam artwork (© their respective publishers).
/// Row headers are 396×188 (2× the 198×94 UI card); heroes are 884×496.
const ROW_ART: &[(u32, &[u8])] = &[
    (2050650, include_bytes!("../../../assets/embedded/2050650.jpg")),
    (3764200, include_bytes!("../../../assets/embedded/3764200.jpg")),
    (2531310, include_bytes!("../../../assets/embedded/2531310.jpg")),
    (3378960, include_bytes!("../../../assets/embedded/3378960.jpg")),
    (287290, include_bytes!("../../../assets/embedded/287290.jpg")),
    (2373990, include_bytes!("../../../assets/embedded/2373990.jpg")),
    (2246340, include_bytes!("../../../assets/embedded/2246340.jpg")),
    (2515020, include_bytes!("../../../assets/embedded/2515020.jpg")),
    (2651280, include_bytes!("../../../assets/embedded/2651280.jpg")),
    (1196590, include_bytes!("../../../assets/embedded/1196590.jpg")),
    (2909400, include_bytes!("../../../assets/embedded/2909400.jpg")),
    (1030840, include_bytes!("../../../assets/embedded/1030840.jpg")),
    (1817190, include_bytes!("../../../assets/embedded/1817190.jpg")),
    (4115450, include_bytes!("../../../assets/embedded/4115450.jpg")),
    (1091500, include_bytes!("../../../assets/embedded/1091500.jpg")),
    (2272360, include_bytes!("../../../assets/embedded/2272360.jpg")),
    (394360, include_bytes!("../../../assets/embedded/394360.jpg")),
    (1623730, include_bytes!("../../../assets/embedded/1623730.jpg")),
    (1245620, include_bytes!("../../../assets/embedded/1245620.jpg")),
    (739630, include_bytes!("../../../assets/embedded/739630.jpg")),
    (2622380, include_bytes!("../../../assets/embedded/2622380.jpg")),
    (3164330, include_bytes!("../../../assets/embedded/3164330.jpg")),
    (1272320, include_bytes!("../../../assets/embedded/1272320.jpg")),
    (1657630, include_bytes!("../../../assets/embedded/1657630.jpg")),
    (5489350, include_bytes!("../../../assets/embedded/5489350.jpg")),
    (2248760, include_bytes!("../../../assets/embedded/2248760.jpg")),
    (1304930, include_bytes!("../../../assets/embedded/1304930.jpg")),
];

const HERO_ART: &[(u32, &[u8])] = &[
    (4115450, include_bytes!("../../../assets/embedded/hero_4115450.jpg")),
    (1091500, include_bytes!("../../../assets/embedded/hero_1091500.jpg")),
    (2272360, include_bytes!("../../../assets/embedded/hero_2272360.jpg")),
];

/// Full-bleed Steam library hero banners used as the immersive game-page backdrop.
const DETAIL_ART: &[(u32, &[u8])] = &[
    (2050650, include_bytes!("../../../assets/embedded/detail_2050650.jpg")),
    (3764200, include_bytes!("../../../assets/embedded/detail_3764200.jpg")),
    (2531310, include_bytes!("../../../assets/embedded/detail_2531310.jpg")),
    (3378960, include_bytes!("../../../assets/embedded/detail_3378960.jpg")),
    (287290, include_bytes!("../../../assets/embedded/detail_287290.jpg")),
    (2373990, include_bytes!("../../../assets/embedded/detail_2373990.jpg")),
    (2246340, include_bytes!("../../../assets/embedded/detail_2246340.jpg")),
    (2515020, include_bytes!("../../../assets/embedded/detail_2515020.jpg")),
    (2651280, include_bytes!("../../../assets/embedded/detail_2651280.jpg")),
    (1196590, include_bytes!("../../../assets/embedded/detail_1196590.jpg")),
    (2909400, include_bytes!("../../../assets/embedded/detail_2909400.jpg")),
    (1030840, include_bytes!("../../../assets/embedded/detail_1030840.jpg")),
    (1817190, include_bytes!("../../../assets/embedded/detail_1817190.jpg")),
];

/// Official portrait cover art (112×168) for the immersive game-page header and cards.
const COVER_ART: &[(u32, &[u8])] = &[
    (2050650, include_bytes!("../../../assets/embedded/cover_2050650.jpg")),
    (3764200, include_bytes!("../../../assets/embedded/cover_3764200.jpg")),
    (2531310, include_bytes!("../../../assets/embedded/cover_2531310.jpg")),
    (3378960, include_bytes!("../../../assets/embedded/cover_3378960.jpg")),
    (287290, include_bytes!("../../../assets/embedded/cover_287290.jpg")),
    (2373990, include_bytes!("../../../assets/embedded/cover_2373990.jpg")),
    (2246340, include_bytes!("../../../assets/embedded/cover_2246340.jpg")),
    (2515020, include_bytes!("../../../assets/embedded/cover_2515020.jpg")),
    (2651280, include_bytes!("../../../assets/embedded/cover_2651280.jpg")),
    (1196590, include_bytes!("../../../assets/embedded/cover_1196590.jpg")),
    (2909400, include_bytes!("../../../assets/embedded/cover_2909400.jpg")),
    (1030840, include_bytes!("../../../assets/embedded/cover_1030840.jpg")),
    (1817190, include_bytes!("../../../assets/embedded/cover_1817190.jpg")),
    (570, include_bytes!("../../../assets/embedded/cover_dota2.jpg")),
    (4126040, include_bytes!("../../../assets/embedded/cover_aniimo.jpg")),
];

/// Square tiles for the sidebar library list. Installed titles use the official 32 px Steam app
/// icons from Steam's local `librarycache`, upscaled to 84 px (Wand's own sidebar source).
const ICON_ART: &[(u32, &[u8])] = &[
    (2050650, include_bytes!("../../../assets/embedded/icon_2050650.jpg")),
    (3764200, include_bytes!("../../../assets/embedded/icon_3764200.jpg")),
    (2531310, include_bytes!("../../../assets/embedded/icon_2531310.jpg")),
    (3378960, include_bytes!("../../../assets/embedded/icon_3378960.jpg")),
    (287290, include_bytes!("../../../assets/embedded/icon_287290.jpg")),
    (2373990, include_bytes!("../../../assets/embedded/icon_2373990.jpg")),
    (2246340, include_bytes!("../../../assets/embedded/icon_2246340.jpg")),
    (2515020, include_bytes!("../../../assets/embedded/icon_2515020.jpg")),
    (2651280, include_bytes!("../../../assets/embedded/icon_2651280.jpg")),
    (1196590, include_bytes!("../../../assets/embedded/icon_1196590.jpg")),
    (2909400, include_bytes!("../../../assets/embedded/icon_2909400.jpg")),
    (1030840, include_bytes!("../../../assets/embedded/icon_1030840.jpg")),
    (1817190, include_bytes!("../../../assets/embedded/icon_1817190.jpg")),
    (4115450, include_bytes!("../../../assets/embedded/icon_4115450.jpg")),
    (1091500, include_bytes!("../../../assets/embedded/icon_1091500.jpg")),
    (2272360, include_bytes!("../../../assets/embedded/icon_2272360.jpg")),
    (394360, include_bytes!("../../../assets/embedded/icon_394360.jpg")),
    (1623730, include_bytes!("../../../assets/embedded/icon_1623730.jpg")),
    (1245620, include_bytes!("../../../assets/embedded/icon_1245620.jpg")),
    (739630, include_bytes!("../../../assets/embedded/icon_739630.jpg")),
    (2622380, include_bytes!("../../../assets/embedded/icon_2622380.jpg")),
    (3164330, include_bytes!("../../../assets/embedded/icon_3164330.jpg")),
    (1272320, include_bytes!("../../../assets/embedded/icon_1272320.jpg")),
    (1657630, include_bytes!("../../../assets/embedded/icon_1657630.jpg")),
    (5489350, include_bytes!("../../../assets/embedded/icon_5489350.jpg")),
    (2248760, include_bytes!("../../../assets/embedded/icon_2248760.jpg")),
    (1304930, include_bytes!("../../../assets/embedded/icon_1304930.jpg")),
];

/// Original procedural cartography backgrounds for the interactive map explorer (1200×600).
const MAP_ART: &[(u32, &[u8])] = &[
    (2050650, include_bytes!("../../../assets/embedded/map_2050650.jpg")),
    (3764200, include_bytes!("../../../assets/embedded/map_3764200.jpg")),
    (2531310, include_bytes!("../../../assets/embedded/map_2531310.jpg")),
    (3378960, include_bytes!("../../../assets/embedded/map_3378960.jpg")),
    (287290, include_bytes!("../../../assets/embedded/map_287290.jpg")),
    (2373990, include_bytes!("../../../assets/embedded/map_2373990.jpg")),
    (2246340, include_bytes!("../../../assets/embedded/map_2246340.jpg")),
    (2515020, include_bytes!("../../../assets/embedded/map_2515020.jpg")),
    (2651280, include_bytes!("../../../assets/embedded/map_2651280.jpg")),
    (1196590, include_bytes!("../../../assets/embedded/map_1196590.jpg")),
    (2909400, include_bytes!("../../../assets/embedded/map_2909400.jpg")),
    (1030840, include_bytes!("../../../assets/embedded/map_1030840.jpg")),
    (1817190, include_bytes!("../../../assets/embedded/map_1817190.jpg")),
];

/// Community Pulse cards: official Steam capsule art where available and original compositions
/// for the two games without a public store capsule.
const PULSE_ART: &[&[u8]] = &[
    include_bytes!("../../../assets/embedded/pulse_0.jpg"),
    include_bytes!("../../../assets/embedded/pulse_1.jpg"),
    include_bytes!("../../../assets/embedded/pulse_2.jpg"),
    include_bytes!("../../../assets/embedded/pulse_3.jpg"),
    include_bytes!("../../../assets/embedded/pulse_4.jpg"),
    include_bytes!("../../../assets/embedded/pulse_5.jpg"),
];

pub struct ArtCache {
    rows: HashMap<u32, TextureHandle>,
    heroes: HashMap<u32, TextureHandle>,
    icons: HashMap<u32, TextureHandle>,
    covers: HashMap<u32, TextureHandle>,
    details: HashMap<u32, TextureHandle>,
    highlights: Vec<TextureHandle>,
    /// Custom C-R-O-X block wordmark built in Wand's geometric lettering (725×109 grid).
    pub logo: Option<TextureHandle>,
    /// Original Crox Pro artwork (cosmic hero + UI mock-up banners), generated for this project.
    #[allow(dead_code)]
    maps: HashMap<u32, TextureHandle>,
    pulse: Vec<TextureHandle>,
    /// Wand 12.82 reference artwork used by the Crox 1.8 parity pass (Pro page, hero, clips).
    pub wand_pro_w: Vec<Option<TextureHandle>>,
    pub wand_clip_features: Vec<Option<TextureHandle>>,
    pub wand_knight: Option<TextureHandle>,
    pub wand_astronaut: Option<TextureHandle>,
    pub wand_stars: Option<TextureHandle>,
    pub wand_rocket: Option<TextureHandle>,
    pub wand_vote: Option<TextureHandle>,
    pub wand_precision_bg: Option<TextureHandle>,
    pub wand_remote_phone: Option<TextureHandle>,
}

impl ArtCache {
    pub fn load(ctx: &Context) -> Self {
        let rows = load_set(ctx, ROW_ART, "crox-row");
        let heroes = load_set(ctx, HERO_ART, "crox-hero");
        let icons = load_set(ctx, ICON_ART, "crox-icon");
        let covers = load_set(ctx, COVER_ART, "crox-cover");
        let details = load_set(ctx, DETAIL_ART, "crox-detail");
        let highlight_bytes: [&[u8]; 4] = [
            include_bytes!("../../../assets/embedded/highlight_0.jpg"),
            include_bytes!("../../../assets/embedded/highlight_1.jpg"),
            include_bytes!("../../../assets/embedded/highlight_2.jpg"),
            include_bytes!("../../../assets/embedded/highlight_3.jpg"),
        ];
        let highlights = highlight_bytes
            .iter()
            .enumerate()
            .filter_map(|(i, bytes)| decode_texture(ctx, &format!("crox-highlight-{i}"), bytes))
            .collect();
        let logo = decode_texture(ctx, "crox-logo-wordmark", include_bytes!("../../../assets/embedded/logo_crox.png"));
        let maps = load_set(ctx, MAP_ART, "crox-map");
        let pulse = PULSE_ART.iter().enumerate().filter_map(|(i, bytes)| decode_texture(ctx, &format!("crox-pulse-{i}"), bytes)).collect();
        let wand_pro_w = [
            include_bytes!("../../../assets/embedded/wand/pro_w_1.png").as_slice(),
            include_bytes!("../../../assets/embedded/wand/pro_w_2.png").as_slice(),
            include_bytes!("../../../assets/embedded/wand/pro_w_3.png").as_slice(),
            include_bytes!("../../../assets/embedded/wand/pro_w_4.png").as_slice(),
            include_bytes!("../../../assets/embedded/wand/pro_w_5.png").as_slice(),
            include_bytes!("../../../assets/embedded/wand/pro_w_6.png").as_slice(),
        ].iter().enumerate().map(|(i, bytes)| decode_texture(ctx, &format!("crox-wand-prow-{i}"), bytes)).collect();
        let wand_clip_features = [
            include_bytes!("../../../assets/embedded/wand/clip_feature_1.png").as_slice(),
            include_bytes!("../../../assets/embedded/wand/clip_feature_2.png").as_slice(),
            include_bytes!("../../../assets/embedded/wand/clip_feature_3.png").as_slice(),
            include_bytes!("../../../assets/embedded/wand/clip_feature_4.png").as_slice(),
        ].iter().enumerate().map(|(i, bytes)| decode_texture(ctx, &format!("crox-wand-clipfeat-{i}"), bytes)).collect();
        let wand_knight = decode_texture(ctx, "crox-wand-knight", include_bytes!("../../../assets/embedded/wand_knight.png"));
        let wand_astronaut = decode_texture(ctx, "crox-wand-astronaut", include_bytes!("../../../assets/embedded/wand_astronaut.png"));
        let wand_stars = decode_texture(ctx, "crox-wand-stars", include_bytes!("../../../assets/embedded/wand_stars.png"));
        let wand_rocket = decode_texture(ctx, "crox-wand-rocket-png", include_bytes!("../../../assets/embedded/wand/rocket.png"));
        let wand_vote = decode_texture(ctx, "crox-wand-vote", include_bytes!("../../../assets/embedded/wand_vote.jpg"));
        let wand_precision_bg = decode_texture(ctx, "crox-wand-precision", include_bytes!("../../../assets/embedded/wand_precision_bg.jpg"));
        let wand_remote_phone = decode_texture(ctx, "crox-wand-remote-phone", include_bytes!("../../../assets/embedded/wand_remote_phone.jpg"));
        Self { rows, heroes, icons, covers, details, highlights, logo, maps, pulse, wand_pro_w, wand_clip_features, wand_knight, wand_astronaut, wand_stars, wand_rocket, wand_vote, wand_precision_bg, wand_remote_phone }
    }

    pub fn row(&self, app_id: u32) -> Option<TextureId> {
        self.rows.get(&app_id).map(TextureHandle::id)
    }

    pub fn hero(&self, app_id: u32) -> Option<TextureId> {
        self.heroes.get(&app_id).map(TextureHandle::id)
    }

    pub fn icon(&self, app_id: u32) -> Option<TextureId> {
        self.icons.get(&app_id).map(TextureHandle::id)
    }

    pub fn detail(&self, app_id: u32) -> Option<TextureId> {
        self.details.get(&app_id).map(TextureHandle::id)
    }

    pub fn cover(&self, app_id: u32) -> Option<TextureId> {
        self.covers.get(&app_id).map(TextureHandle::id)
    }

    pub fn highlight(&self, index: usize) -> Option<TextureId> {
        self.highlights.get(index).map(TextureHandle::id)
    }

    #[allow(dead_code)]
    pub fn map_bg(&self, app_id: u32) -> Option<TextureId> {
        self.maps.get(&app_id).map(TextureHandle::id)
    }

    pub fn pulse_bg(&self, index: usize) -> Option<TextureId> {
        self.pulse.get(index).map(TextureHandle::id)
    }
}

fn load_set(ctx: &Context, art: &[(u32, &[u8])], prefix: &str) -> HashMap<u32, TextureHandle> {
    let mut out = HashMap::new();
    for (app_id, bytes) in art {
        if let Some(tex) = decode_texture(ctx, &format!("{prefix}-{app_id}"), bytes) {
            out.insert(*app_id, tex);
        }
    }
    out
}

fn decode_texture(ctx: &Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let decoded = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let color = ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    Some(ctx.load_texture(name, color, TextureOptions::LINEAR))
}
