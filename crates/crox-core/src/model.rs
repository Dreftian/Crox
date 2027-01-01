use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::theme::WandTheme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    Es,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SoundPack {
    #[default]
    Boopie,
    Melodic,
    Percussive,
    Retro,
}

impl SoundPack {
    pub const ALL: [SoundPack; 4] = [
        SoundPack::Boopie,
        SoundPack::Melodic,
        SoundPack::Percussive,
        SoundPack::Retro,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SoundPack::Boopie => "Boopie",
            SoundPack::Melodic => "Melodic",
            SoundPack::Percussive => "Percussive",
            SoundPack::Retro => "Retro",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CloseBehavior {
    #[default]
    MinimizeToTray,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FocusDotStyle {
    #[default]
    Dot,
    Crosshair,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FocusDotColor {
    #[default]
    Lime,
    White,
    Yellow,
    Cyan,
}

impl FocusDotColor {
    pub fn rgb(self) -> [u8; 3] {
        match self {
            FocusDotColor::Lime => [231, 255, 12],
            FocusDotColor::White => [245, 245, 245],
            FocusDotColor::Yellow => [255, 194, 32],
            FocusDotColor::Cyan => [0, 199, 242],
        }
    }
}

/// All 12 mod categories extracted from Wand 12.82.0 `es-ES.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum ModCategory {
    Player,
    Weapons,
    Combat,
    Enemies,
    Inventory,
    Physics,
    Stats,
    Vehicles,
    Teleport,
    Game,
    Challenge,
}

impl ModCategory {
    pub const ALL: [ModCategory; 11] = [
        ModCategory::Player,
        ModCategory::Weapons,
        ModCategory::Combat,
        ModCategory::Enemies,
        ModCategory::Inventory,
        ModCategory::Physics,
        ModCategory::Stats,
        ModCategory::Vehicles,
        ModCategory::Teleport,
        ModCategory::Game,
        ModCategory::Challenge,
    ];

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (ModCategory::Player, Language::Es) => "Jugador",
            (ModCategory::Player, Language::En) => "Player",
            (ModCategory::Weapons, Language::Es) => "Armas",
            (ModCategory::Weapons, Language::En) => "Weapons",
            (ModCategory::Combat, Language::Es) => "Combate",
            (ModCategory::Combat, Language::En) => "Combat",
            (ModCategory::Enemies, Language::Es) => "Enemigos",
            (ModCategory::Enemies, Language::En) => "Enemies",
            (ModCategory::Inventory, Language::Es) => "Inventario",
            (ModCategory::Inventory, Language::En) => "Inventory",
            (ModCategory::Physics, Language::Es) => "Física",
            (ModCategory::Physics, Language::En) => "Physics",
            (ModCategory::Stats, Language::Es) => "Estadísticas",
            (ModCategory::Stats, Language::En) => "Stats",
            (ModCategory::Vehicles, Language::Es) => "Vehículos",
            (ModCategory::Vehicles, Language::En) => "Vehicles",
            (ModCategory::Teleport, Language::Es) => "Teletransporte",
            (ModCategory::Teleport, Language::En) => "Teleport",
            (ModCategory::Game, Language::Es) => "Juego",
            (ModCategory::Game, Language::En) => "Game",
            (ModCategory::Challenge, Language::Es) => "Desafío",
            (ModCategory::Challenge, Language::En) => "Challenge",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ModKind {
    Toggle { enabled: bool },
    Numeric { value: f32, min: f32, max: f32, step: f32, unit: String },
    Action { last_triggered: Option<String>, count: u32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModEntry {
    pub id: String,
    pub name_es: String,
    pub name_en: String,
    pub description_es: String,
    pub description_en: String,
    pub category: ModCategory,
    pub hotkey: String,
    #[serde(default)]
    pub default_hotkey: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default = "default_tier")]
    pub tier: char,
    pub kind: ModKind,
}

fn default_tier() -> char { 'B' }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GameFeatures {
    pub customize: bool,
    pub map: bool,
    pub guide: bool,
    pub clips: bool,
    pub teleport: bool,
}

/// Compatibility state computed per game against the real engine and installed build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CompatStatus {
    Verified,
    #[default]
    CatalogOnly,
    RequiresUpdate,
    Retired,
    AntiCheatBlocked,
}

impl CompatStatus {
    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (CompatStatus::Verified, Language::Es) => "Verificado",
            (CompatStatus::Verified, Language::En) => "Verified",
            (CompatStatus::CatalogOnly, Language::Es) => "Solo catálogo",
            (CompatStatus::CatalogOnly, Language::En) => "Catalog only",
            (CompatStatus::RequiresUpdate, Language::Es) => "Requiere actualización",
            (CompatStatus::RequiresUpdate, Language::En) => "Requires update",
            (CompatStatus::Retired, Language::Es) => "Retirado",
            (CompatStatus::Retired, Language::En) => "Retired",
            (CompatStatus::AntiCheatBlocked, Language::Es) => "Anti-cheat / sin mods",
            (CompatStatus::AntiCheatBlocked, Language::En) => "Anti-cheat / no mods",
        }
    }
}

/// Named preset saving enabled toggles and numeric values for a single game.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModPreset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub enabled_mod_ids: Vec<String>,
    #[serde(default)]
    pub numeric_values: BTreeMap<String, f32>,
}

/// One changelog entry displayed inside the game detail sheet.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChangelogEntry {
    pub version: String,
    pub date: String,
    pub summary_es: String,
    pub summary_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub title: String,
    pub platform: String,
    pub genre: String,
    pub exe_name: String,
    #[serde(default)]
    pub custom_exe_path: Option<String>,
    #[serde(default)]
    pub steam_app_id: Option<u32>,
    /// External storefront identity (Epic: `epic:<AppName>`), independent of Steam AppID.
    #[serde(default)]
    pub external_id: Option<String>,
    #[serde(default)]
    pub install_dir: Option<String>,
    #[serde(default)]
    pub size_bytes: u64,
    #[serde(default)]
    pub last_played: Option<String>,
    #[serde(default)]
    pub verified: bool,
    pub version: String,
    pub creator: String,
    pub updated_at: String,
    pub players_label: String,
    pub accent_rgb: [u8; 3],
    pub favorite: bool,
    pub followed: bool,
    pub supported: bool,
    pub autoclip_score: u32,
    pub autoclip_rank: Option<u32>,
    pub total_play_minutes: u64,
    pub notes_es: String,
    pub notes_en: String,
    pub features: GameFeatures,
    pub mods: Vec<ModEntry>,
    /// Custom CLI launch options passed when starting this game (e.g. `-dx12 -skipintro`).
    #[serde(default)]
    pub launch_args: String,
    /// Expected Steam buildid for the verified memory profile (when known).
    #[serde(default)]
    pub expected_build_id: Option<String>,
    #[serde(default)]
    pub compat_status: CompatStatus,
    #[serde(default)]
    pub compat_note_es: String,
    #[serde(default)]
    pub compat_note_en: String,
    #[serde(default)]
    pub changelog: Vec<ChangelogEntry>,
    #[serde(default)]
    pub presets: Vec<ModPreset>,
    #[serde(default)]
    pub hide_in_sidebar: bool,
    #[serde(default)]
    pub game_hotkeys_disabled: bool,
}

impl Game {
    pub fn active_mods_count(&self) -> usize {
        self.mods
            .iter()
            .filter(|m| matches!(m.kind, ModKind::Toggle { enabled: true }))
            .count()
    }

    /// Extracts the numeric Steam buildid if `version` has the form `build <digits>`.
    pub fn installed_build_id(&self) -> Option<&str> {
        self.version.strip_prefix("build ").map(str::trim).filter(|s| !s.is_empty())
    }

    /// Returns the live compatibility status, flagging `RequiresUpdate` when the
    /// installed Steam build no longer matches `expected_build_id`.
    pub fn effective_compat_status(&self) -> CompatStatus {
        if let (Some(expected), Some(actual)) = (self.expected_build_id.as_deref(), self.installed_build_id()) {
            if !expected.is_empty() && expected != actual {
                return CompatStatus::RequiresUpdate;
            }
        }
        self.compat_status
    }

    pub fn store_badge(&self) -> &'static str {
        if self.steam_app_id.is_some() {
            "STEAM"
        } else if let Some(ext) = self.external_id.as_deref() {
            if ext.starts_with("epic:") { "EPIC" }
            else if ext.starts_with("gog:") { "GOG" }
            else if ext.starts_with("xbox:") { "XBOX" }
            else { "LOCAL" }
        } else {
            "LOCAL"
        }
    }

    pub fn is_installed(&self) -> bool {
        self.steam_app_id.is_some() || self.external_id.is_some()
            || self.custom_exe_path
                .as_deref()
                .map(|p| std::path::Path::new(p).exists())
                .unwrap_or(false)
    }

    pub fn size_label(&self) -> String {
        if self.size_bytes == 0 {
            return "—".to_string();
        }
        let gb = self.size_bytes as f64 / 1_073_741_824.0;
        if gb >= 1.0 {
            format!("{gb:.1} GB")
        } else {
            format!("{:.0} MB", self.size_bytes as f64 / 1_048_576.0)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueItem {
    pub id: String,
    pub title: String,
    pub platform: String,
    pub kind_es: String,
    pub kind_en: String,
    pub position: u32,
    pub boosts: u32,
    pub creator: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapPin {
    pub id: String,
    pub game_id: String,
    pub label: String,
    pub category: String,
    pub x: f32,
    pub y: f32,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipEntry {
    pub id: String,
    pub game_title: String,
    pub event_label: String,
    pub tier: char,
    pub duration_secs: u32,
    pub created_at: String,
    pub active_mods: Vec<String>,
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub game_id: String,
    pub game_title: String,
    pub started_at: String,
    pub duration_secs: u64,
    pub mods_used: usize,
}

fn default_remote_port() -> u16 { 17840 }
fn default_opacity() -> f32 { 0.9 }
fn d_true() -> bool { true }
fn d_stable() -> String { "stable".into() }
fn d_30() -> u32 { 30 }
fn d_alt_v() -> String { "Alt V".into() }
fn d_50_u8() -> u8 { 50 }
fn d_1080p60() -> String { "1080p60".into() }
fn d_on_close() -> String { "on_close".into() }
fn d_account() -> String {
    std::env::var("USERNAME").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "Jugador".into())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub theme: WandTheme,
    #[serde(default)]
    pub sound_pack: SoundPack,
    #[serde(default)]
    pub sound_enabled: bool,
    #[serde(default)]
    pub hotkeys_enabled: bool,
    #[serde(default)]
    pub save_mods_enabled: bool,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default)]
    pub discord_presence: bool,
    #[serde(default)]
    pub close_behavior: CloseBehavior,
    #[serde(default)]
    pub overlay_hotkey: String,
    #[serde(default)]
    pub overlay_enabled: bool,
    #[serde(default)]
    pub overlay_window_open: bool,
    #[serde(default)]
    pub focus_dot_enabled: bool,
    #[serde(default)]
    pub focus_dot_style: FocusDotStyle,
    #[serde(default)]
    pub focus_dot_color: FocusDotColor,
    #[serde(default)]
    pub focus_dot_size: f32,
    #[serde(default = "default_opacity")]
    pub focus_dot_opacity: f32,
    #[serde(default)]
    pub high_contrast: bool,
    #[serde(default)]
    pub capture_folder: String,
    #[serde(default)]
    pub auto_highlights_enabled: bool,
    #[serde(default)]
    pub remote_pin: String,
    #[serde(default)]
    pub remote_server_enabled: bool,
    #[serde(default = "default_remote_port")]
    pub remote_port: u16,
    // --- Crox 1.2 settings (all backward compatible with older state.json files) ---
    #[serde(default)]
    pub start_minimized: bool,
    #[serde(default = "d_true")]
    pub language_auto: bool,
    #[serde(default = "d_stable")]
    pub release_channel: String,
    #[serde(default = "d_true")]
    pub animations_enabled: bool,
    #[serde(default = "d_true")]
    pub auto_clip_audio: bool,
    #[serde(default = "d_30")]
    pub clip_buffer_secs: u32,
    /// Duración (segundos) que se conservan los momentos destacados instantáneos.
    /// Independiente de `clip_buffer_secs`, que controla el búfer de grabación.
    #[serde(default = "d_30")]
    pub clip_highlight_secs: u32,
    #[serde(default = "d_true")]
    pub session_history_enabled: bool,
    #[serde(default = "d_30")]
    pub session_retention_days: u32,
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default)]
    pub large_text: bool,
    #[serde(default = "d_account")]
    pub account_name: String,
    #[serde(default)]
    pub account_email: String,
    #[serde(default = "d_true")]
    pub notifications_enabled: bool,
    #[serde(default = "d_true")]
    pub notify_updates: bool,
    #[serde(default = "d_true")]
    pub notify_highlights: bool,
    #[serde(default = "d_true")]
    pub notify_sound: bool,
    // --- Crox 1.3: live Wand 12.82.0 parity preferences (all backward compatible) ---
    #[serde(default = "d_true")]
    pub new_overlay_enabled: bool,
    #[serde(default)]
    pub overlay_hotkey_alt: bool,
    #[serde(default)]
    pub voice_disabled: bool,
    /// Atajo de voz editable (por defecto Alt V).
    #[serde(default = "d_alt_v")]
    pub voice_hotkey: String,
    #[serde(default = "d_true")]
    pub game_guide_enabled: bool,
    #[serde(default = "d_true")]
    pub auto_pin_mods: bool,
    #[serde(default = "d_true")]
    pub mod_sounds: bool,
    #[serde(default = "d_true")]
    pub highlight_pins_on_map: bool,
    #[serde(default = "d_true")]
    pub auto_highlight_events: bool,
    // --- Crox 1.13: additional live Wand 12.82.0 settings parity ---
    #[serde(default = "d_50_u8")]
    pub mod_volume: u8,
    #[serde(default = "d_1080p60")]
    pub capture_quality: String,
    #[serde(default)]
    pub capture_mic: bool,
    #[serde(default)]
    pub cloud_storage_enabled: bool,
    #[serde(default = "d_on_close")]
    pub cloud_upload_mode: String,
    #[serde(default = "d_true")]
    pub keep_local_after_upload: bool,
    #[serde(default = "d_true")]
    pub notify_game_launch: bool,
    #[serde(default = "d_true")]
    pub notify_new_games: bool,
    // --- Crox 1.17: WeMod community QoL settings (backward compatible) ---
    /// Allows users who only want mods to hide interactive map UI completely.
    #[serde(default = "d_true")]
    pub maps_enabled: bool,
    /// Optional post-session summary (disabled by default to avoid intrusive pop-ups).
    #[serde(default)]
    pub after_session_report: bool,
    /// Last saved main window position, validated against monitors at startup.
    #[serde(default)]
    pub window_pos: Option<[f32; 2]>,
}

impl Default for AppSettings {
    fn default() -> Self {
        let captures = dirs::video_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("C:\\Users\\Public\\Videos"))
            .join("Crox")
            .to_string_lossy()
            .to_string();
        Self {
            language: Language::Es,
            theme: WandTheme::Ultrabeam,
            sound_pack: SoundPack::Boopie,
            sound_enabled: true,
            hotkeys_enabled: true,
            save_mods_enabled: true,
            auto_start: false,
            discord_presence: true,
            close_behavior: CloseBehavior::MinimizeToTray,
            overlay_hotkey: "Alt+O".to_string(),
            overlay_enabled: true,
            overlay_window_open: false,
            focus_dot_enabled: false,
            focus_dot_style: FocusDotStyle::Crosshair,
            focus_dot_color: FocusDotColor::Lime,
            focus_dot_size: 14.0,
            focus_dot_opacity: 0.9,
            high_contrast: false,
            capture_folder: captures,
            auto_highlights_enabled: true,
            remote_pin: "482-910".to_string(),
            remote_server_enabled: false,
            remote_port: 17840,
            start_minimized: false,
            language_auto: true,
            release_channel: "stable".into(),
            animations_enabled: true,
            auto_clip_audio: true,
            clip_buffer_secs: 30,
            clip_highlight_secs: 30,
            session_history_enabled: true,
            session_retention_days: 30,
            reduce_motion: false,
            large_text: false,
            account_name: d_account(),
            account_email: "cuenta.local@crox.app".into(),
            notifications_enabled: true,
            notify_updates: true,
            notify_highlights: true,
            notify_sound: true,
            new_overlay_enabled: true,
            overlay_hotkey_alt: false,
            voice_disabled: false,
            voice_hotkey: "Alt V".into(),
            game_guide_enabled: true,
            auto_pin_mods: true,
            mod_sounds: true,
            highlight_pins_on_map: true,
            auto_highlight_events: true,
            mod_volume: 50,
            capture_quality: "1080p60".into(),
            capture_mic: false,
            cloud_storage_enabled: false,
            cloud_upload_mode: "on_close".into(),
            keep_local_after_upload: true,
            notify_game_launch: true,
            notify_new_games: true,
            maps_enabled: true,
            after_session_report: false,
            window_pos: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    #[serde(default)]
    pub catalog_rev: u32,
    #[serde(default)]
    pub settings: AppSettings,
    #[serde(default)]
    pub boost_balance: u32,
    #[serde(default)]
    pub games: Vec<Game>,
    #[serde(default)]
    pub queue: Vec<QueueItem>,
    #[serde(default)]
    pub map_pins: Vec<MapPin>,
    #[serde(default)]
    pub clips: Vec<ClipEntry>,
    #[serde(default)]
    pub sessions: Vec<SessionRecord>,
    /// Crox Pro is a local demonstration in this build: these flags drive the UI and the
    /// sample benefits, never a real subscription or charge.
    #[serde(default)]
    pub pro_demo_active: bool,
    #[serde(default)]
    pub pro_plan: String,
    /// Pulse: boosts emitidos por el usuario en esta instalación y recompensa diaria local.
    #[serde(default)]
    pub pulse_votes: u32,
    #[serde(default)]
    pub pulse_last_daily: String,
    #[serde(default)]
    pub pulse_streak: u32,
    #[serde(default)]
    pub pulse_voted_ids: Vec<String>,
    /// Descubrimientos de mapas (ids de POI marcados como encontrados por el usuario).
    #[serde(default)]
    pub map_found: Vec<String>,
}

impl AppState {
    pub fn find_game(&self, id: &str) -> Option<&Game> {
        self.games.iter().find(|g| g.id == id)
    }

    pub fn find_game_mut(&mut self, id: &str) -> Option<&mut Game> {
        self.games.iter_mut().find(|g| g.id == id)
    }
}

#[cfg(test)]
mod clip_duration_tests {
    use super::AppSettings;

    #[test]
    fn highlight_duration_is_independent_from_buffer() {
        let defaults: AppSettings = serde_json::from_str("{}").expect("defaults");
        assert_eq!(defaults.clip_highlight_secs, 30);
        assert_eq!(defaults.clip_buffer_secs, 30);
        assert!(defaults.maps_enabled);
        assert!(!defaults.after_session_report);
        assert_eq!(defaults.window_pos, None);
        let edited: AppSettings = serde_json::from_str(r#"{"clip_buffer_secs": 90, "clip_highlight_secs": 15}"#).expect("custom");
        assert_eq!(edited.clip_buffer_secs, 90);
        assert_eq!(edited.clip_highlight_secs, 15);
        let legacy: AppSettings = serde_json::from_str(r#"{"clip_buffer_secs": 45}"#).expect("legacy");
        assert_eq!(legacy.clip_buffer_secs, 45);
        assert_eq!(legacy.clip_highlight_secs, 30);
    }

    #[test]
    fn compat_status_flags_build_mismatch_automatically() {
        use super::{CompatStatus, Game, GameFeatures};
        let mut g = Game {
            id: "steam-287290".into(), title: "RE2".into(), platform: "Steam".into(), genre: String::new(),
            exe_name: "rerev2.exe".into(), custom_exe_path: None, steam_app_id: Some(287290),
            external_id: None, install_dir: None, size_bytes: 0, last_played: None, verified: true,
            version: "build 12345".into(), creator: String::new(), updated_at: String::new(),
            players_label: String::new(), accent_rgb: [0, 0, 0], favorite: false, followed: false,
            supported: true, autoclip_score: 0, autoclip_rank: None, total_play_minutes: 0,
            notes_es: String::new(), notes_en: String::new(), features: GameFeatures::default(), mods: vec![],
            launch_args: String::new(), expected_build_id: Some("12345".into()),
            compat_status: CompatStatus::Verified, compat_note_es: String::new(), compat_note_en: String::new(),
            changelog: vec![], presets: vec![], hide_in_sidebar: false, game_hotkeys_disabled: false,
        };
        assert_eq!(g.effective_compat_status(), CompatStatus::Verified);
        assert_eq!(g.store_badge(), "STEAM");
        g.version = "build 99999".into();
        assert_eq!(g.effective_compat_status(), CompatStatus::RequiresUpdate);
    }
}
