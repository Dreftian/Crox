//! Real trainer metadata extracted from the public trainer blueprints that Wand 12.82.0
//! cached locally. Only user-facing metadata is bundled: names, Spanish translations,
//! categories, hotkeys and parameter ranges. Targets, loader binaries and account data
//! are intentionally NOT part of this dataset.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::model::{ModCategory, ModEntry, ModKind};

const REAL_TRAINERS_JSON: &str = include_str!("../data/trainers_real.json");

#[derive(Debug, Clone, Deserialize)]
pub struct RealDataset {
    pub schema_version: u32,
    pub totals: RealTotals,
    pub games: Vec<RealGame>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RealTotals {
    pub games: usize,
    pub mods: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RealGame {
    pub steam_app_id: u32,
    pub wand_game_id: u64,
    pub trainer_id: u64,
    pub title: String,
    pub cheats: Vec<RealCheat>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RealCheat {
    pub id: String,
    pub en: String,
    pub es: String,
    #[serde(default)]
    pub desc_es: String,
    #[serde(default)]
    pub desc_en: String,
    #[serde(default)]
    pub instr_es: String,
    #[serde(default)]
    pub instr_en: String,
    #[serde(default)]
    pub cat: String,
    pub kind: String,
    #[serde(default)]
    pub flags: u64,
    #[serde(default)]
    pub hotkeys: Vec<Vec<u32>>,
    #[serde(default)]
    pub args: RealArgs,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RealArgs {
    #[serde(default)]
    pub min: Option<f32>,
    #[serde(default)]
    pub max: Option<f32>,
    #[serde(default)]
    pub step: Option<f32>,
    #[serde(default, rename = "default")]
    pub default_value: Option<f32>,
    #[serde(default)]
    pub options: Option<Vec<serde_json::Value>>,
}

/// Parsed once; the embedded JSON is validated by the test-suite.
pub fn real_dataset() -> &'static RealDataset {
    static DATASET: OnceLock<RealDataset> = OnceLock::new();
    DATASET.get_or_init(|| {
        serde_json::from_str::<RealDataset>(REAL_TRAINERS_JSON)
            .expect("embedded trainers_real.json must be valid")
    })
}

/// Returns the real trainer metadata for an installed Steam title, if available.
pub fn real_mods_for_steam_app(app_id: u32) -> Option<Vec<ModEntry>> {
    real_dataset()
        .games
        .iter()
        .find(|g| g.steam_app_id == app_id)
        .map(|g| g.cheats.iter().map(cheat_to_mod).collect())
}

/// (games, mods) currently embedded.
pub fn real_stats() -> (usize, usize) {
    let ds = real_dataset();
    (ds.games.len(), ds.totals.mods)
}

fn nonempty(a: &str, b: &str) -> String {
    let a = a.trim();
    let b = b.trim();
    match (a.is_empty(), b.is_empty()) {
        (false, false) => format!("{a} {b}"),
        (false, true) => a.to_string(),
        (true, false) => b.to_string(),
        (true, true) => String::new(),
    }
}

fn map_category(raw: &str) -> ModCategory {
    match raw {
        "player" => ModCategory::Player,
        "weapons" => ModCategory::Weapons,
        "combat" => ModCategory::Combat,
        "enemies" => ModCategory::Enemies,
        "inventory" => ModCategory::Inventory,
        "physics" => ModCategory::Physics,
        "stats" => ModCategory::Stats,
        "vehicles" => ModCategory::Vehicles,
        "teleport" => ModCategory::Teleport,
        "challenge" => ModCategory::Challenge,
        _ => ModCategory::Game,
    }
}

fn key_label(code: u32) -> String {
    match code {
        16 => "Shift".into(),
        17 => "Ctrl".into(),
        18 => "Alt".into(),
        32 => "Space".into(),
        13 => "Enter".into(),
        9 => "Tab".into(),
        27 => "Esc".into(),
        48..=57 => ((b'0' + (code - 48) as u8) as char).to_string(),
        65..=90 => ((b'A' + (code - 65) as u8) as char).to_string(),
        96 => "Num0".into(),
        97..=105 => format!("Num{}", code - 96),
        112..=123 => format!("F{}", code - 111),
        186 => ";".into(),
        187 => "=".into(),
        188 => ",".into(),
        189 => "-".into(),
        190 => ".".into(),
        191 => "/".into(),
        192 => "`".into(),
        219 => "[".into(),
        220 => "\\".into(),
        221 => "]".into(),
        222 => "'".into(),
        other => format!("K{other}"),
    }
}

fn format_hotkey(keys: &[Vec<u32>]) -> String {
    let Some(first) = keys.first() else { return "—".into() };
    if first.is_empty() { return "—".into() }
    // Modifier codes first (Shift/Ctrl/Alt), then the main key.
    let mut mods: Vec<String> = Vec::new();
    let mut main: Option<String> = None;
    for (i, code) in first.iter().enumerate() {
        let label = key_label(*code);
        if i + 1 < first.len() && matches!(*code, 16..=18) {
            mods.push(label);
        } else if i == first.len() - 1 {
            main = Some(label);
        } else {
            mods.push(label);
        }
    }
    let mut parts = mods;
    if let Some(key) = main { parts.push(key); }
    if parts.is_empty() { "—".into() } else { parts.join("+") }
}

fn option_text(options: &[serde_json::Value]) -> String {
    options
        .iter()
        .map(|v| match v {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Converts one cached blueprint cheat into Crox's local profile mod model.
/// Complex Wand controls are adapted honestly: slider/number -> numeric stepper,
/// button/incremental/selection -> repeatable local action with its options documented.
fn cheat_to_mod(c: &RealCheat) -> ModEntry {
    let mut desc_es = nonempty(&c.desc_es, &c.instr_es);
    let mut desc_en = nonempty(&c.desc_en, &c.instr_en);
    let kind = match c.kind.as_str() {
        "toggle" => ModKind::Toggle { enabled: false },
        "slider" | "number" => {
            let min = c.args.min.unwrap_or(0.0);
            let max = c.args.max.unwrap_or(100.0).max(min);
            let step = c.args.step.filter(|s| *s > 0.0).unwrap_or(1.0);
            let fallback = if min <= 0.0 && max >= 0.0 { 0.0 } else { min };
            let value = c.args.default_value.unwrap_or(fallback).clamp(min, max);
            ModKind::Numeric { value, min, max, step, unit: String::new() }
        }
        "button" => ModKind::Action { last_triggered: None, count: 0 },
        "incremental" | "selection" => {
            if let Some(opts) = &c.args.options {
                if c.kind == "selection" {
                    let list = option_text(opts);
                    if !desc_es.is_empty() { desc_es.push(' '); }
                    desc_es.push_str(&format!("Opciones: {list}."));
                    if !desc_en.is_empty() { desc_en.push(' '); }
                    desc_en.push_str(&format!("Options: {list}."));
                } else {
                    let list = option_text(opts);
                    if !desc_es.is_empty() { desc_es.push(' '); }
                    desc_es.push_str(&format!("Incrementos disponibles por uso: {list}."));
                    if !desc_en.is_empty() { desc_en.push(' '); }
                    desc_en.push_str(&format!("Increments available per use: {list}."));
                }
            }
            ModKind::Action { last_triggered: None, count: 0 }
        }
        _ => ModKind::Action { last_triggered: None, count: 0 },
    };
    let hk = format_hotkey(&c.hotkeys);
    ModEntry {
        id: c.id.clone(),
        name_es: if c.es.trim().is_empty() { c.en.clone() } else { c.es.clone() },
        name_en: c.en.clone(),
        description_es: desc_es,
        description_en: desc_en,
        category: map_category(&c.cat),
        hotkey: hk.clone(),
        default_hotkey: hk,
        pinned: false,
        tier: if c.flags & 1 != 0 { 'A' } else { 'B' },
        kind,
    }
}

/// Backfills compatibility metadata, RE2 changelog, and missing default_hotkey fields
/// for profiles loaded from older `state.json` files.
pub fn apply_compat_metadata(game: &mut crate::model::Game) -> bool {
    use crate::model::CompatStatus;
    let mut changed = false;
    if game.steam_app_id == Some(287290) {
        if game.compat_status != CompatStatus::Verified {
            game.compat_status = CompatStatus::Verified;
            changed = true;
        }
        if game.compat_note_es.is_empty() {
            game.compat_note_es = "RE2 v5.00 x86 (TimeDateStamp 0x5C9057AC): 7/8 controles activos (4 escritura + 3 hooks). Mega XP bloqueado.".into();
            changed = true;
        }
        if game.compat_note_en.is_empty() {
            game.compat_note_en = "RE2 v5.00 x86 (TimeDateStamp 0x5C9057AC): 7/8 active controls (4 memory + 3 hooks). Mega XP blocked.".into();
            changed = true;
        }
        if game.changelog.is_empty() {
            game.changelog = crate::catalog::default_changelog_for(287290);
            changed = true;
        }
    } else if matches!(game.steam_app_id, Some(570) | Some(4126040)) && game.compat_status != CompatStatus::AntiCheatBlocked {
        game.compat_status = CompatStatus::AntiCheatBlocked;
        if game.compat_note_es.is_empty() {
            game.compat_note_es = "Título multijugador/protegido: Crox solo permite lanzarlo sin mods.".into();
        }
        if game.compat_note_en.is_empty() {
            game.compat_note_en = "Multiplayer/protected title: Crox only allows launching it without mods.".into();
        }
        changed = true;
    }
    // Fill default_hotkey on legacy mods using real trainer metadata when available.
    let real_map: Option<std::collections::HashMap<String, String>> = game
        .steam_app_id
        .and_then(real_mods_for_steam_app)
        .map(|list| list.into_iter().map(|m| (m.id, m.default_hotkey)).collect());
    for m in &mut game.mods {
        if m.default_hotkey.is_empty() {
            let fallback = real_map
                .as_ref()
                .and_then(|map| map.get(&m.id))
                .cloned()
                .unwrap_or_else(|| m.hotkey.clone());
            m.default_hotkey = fallback;
            changed = true;
        }
    }
    changed
}

/// Upgrades a stored game profile to the real trainer mods without dropping user-made mods.
/// Toggle/value state is carried over when an old template mod has the same English name.
/// Returns true when the profile changed.
pub fn merge_real_mods_into_game(game: &mut crate::model::Game, steam_app_id: u32) -> bool {
    let Some(real) = real_mods_for_steam_app(steam_app_id) else { return false };
    // Wand muestra tres mods fijados por defecto en RE Revelations 2 (y siguen en su categoría).
    let mut pinned_migrated = false;
    if steam_app_id == 287290 && game.mods.iter().all(|m| !m.pinned) {
        for m in game.mods.iter_mut() {
            if matches!(m.id.as_str(), "jjd84fso" | "9qtu0axl" | "7ce0se0e") { m.pinned = true; pinned_migrated = true; }
        }
    }
    let already = real.iter().all(|r| game.mods.iter().any(|m| m.id == r.id));
    if already { return pinned_migrated; }
    let mut new_mods = real;
    for nm in new_mods.iter_mut() {
        let old = game.mods.iter().find(|o| {
            !o.id.starts_with("mod-")
                && o.name_en.eq_ignore_ascii_case(&nm.name_en)
                && std::mem::discriminant(&o.kind) == std::mem::discriminant(&nm.kind)
        });
        if let Some(o) = old {
            nm.pinned = o.pinned;
            match (&mut nm.kind, &o.kind) {
                (ModKind::Toggle { enabled }, ModKind::Toggle { enabled: prev }) => *enabled = *prev,
                (ModKind::Numeric { value, min, max, .. }, ModKind::Numeric { value: prev, .. }) => {
                    *value = prev.clamp(*min, *max);
                }
                (ModKind::Action { count, last_triggered }, ModKind::Action { count: prev, last_triggered: lp }) => {
                    *count = *prev;
                    *last_triggered = lp.clone();
                }
                _ => {}
            }
        }
    }
    for old in game.mods.drain(..) {
        if old.id.starts_with("mod-") { new_mods.push(old); }
    }
    game.mods = new_mods;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dataset_contains_all_13_installed_trainers_with_400_mods() {
        assert_eq!(real_stats(), (13, 400));
        let counts: Vec<(u32, usize)> = real_dataset().games.iter().map(|g| (g.steam_app_id, g.cheats.len())).collect();
        for (app, n) in [(3764200u32, 29usize), (2050650, 57), (2531310, 31), (1030840, 7), (1196590, 23), (2246340, 59)] {
            assert_eq!(counts.iter().find(|(a, _)| *a == app).map(|(_, n)| *n), Some(n), "app {app}");
        }
    }

    #[test]
    fn real_mods_are_localised_and_kept_read_only_as_metadata() {
        let req = real_mods_for_steam_app(3764200).unwrap();
        assert_eq!(req[0].name_es, "Modo Dios/Ignorar Golpes");
        assert!(req.iter().any(|m| m.name_es == "Salud Ilimitada" && m.tier == 'A'));
        let ammo = req.iter().find(|m| m.name_en == "Unlimited Ammo").unwrap();
        assert!(ammo.description_es.contains("munición de reserva"), "{}", ammo.description_es);
        assert!(req.iter().all(|m| !m.name_es.is_empty() && !m.name_es.contains('\u{fffd}')));
        assert_eq!(req.iter().filter(|m| matches!(m.kind, ModKind::Toggle { .. })).count(), 19);
        assert_eq!(req.iter().filter(|m| matches!(m.kind, ModKind::Numeric { .. })).count(), 10);
        assert_eq!(req.iter().filter(|m| matches!(m.kind, ModKind::Action { .. })).count(), 0);
    }

    #[test]
    fn sliders_actions_and_options_are_mapped_without_loader_details() {
        let req = real_mods_for_steam_app(3764200).unwrap();
        let defense = req.iter().find(|m| m.name_en == "Defense Multiplier").unwrap();
        match defense.kind { ModKind::Numeric { min, max, step, .. } => { assert_eq!((min, max, step), (0.0, 100.0, 0.1)); }, _ => panic!("numeric expected") }
        let re4 = real_mods_for_steam_app(2050650).unwrap();
        let weapons = re4.iter().find(|m| m.name_es == "Añadir armas").unwrap();
        assert!(matches!(weapons.kind, ModKind::Action { .. }));
        assert!(weapons.description_es.contains("Opciones: SG-09 R"));
        let tlou = real_mods_for_steam_app(2531310).unwrap();
        let screws = tlou.iter().find(|m| m.name_en == "Add Screws").unwrap();
        assert!(screws.description_es.contains("1, 10, 50, 100, 1000"));
        // Hotkeys are readable labels, not raw key codes.
        assert!(req.iter().all(|m| !m.hotkey.is_empty() && !m.hotkey.starts_with("[")),);
    }

    #[test]
    fn merge_preserves_user_toggle_and_custom_mods() {
        use crate::catalog::starter_mods_for;
        use crate::model::{CompatStatus, GameFeatures, Game};
        let mut g = Game {
            id: "steam-3764200".into(), title: "Resident Evil Requiem".into(), platform: "Steam".into(), genre: String::new(), exe_name: String::new(),
            custom_exe_path: None, steam_app_id: Some(3764200), external_id: None, install_dir: None, size_bytes: 0, last_played: None,
            verified: true, version: String::new(), creator: String::new(), updated_at: String::new(), players_label: String::new(),
            accent_rgb: [0, 255, 255], favorite: false, followed: false, supported: true, autoclip_score: 0, autoclip_rank: None,
            total_play_minutes: 0, notes_es: String::new(), notes_en: String::new(), features: GameFeatures::default(), mods: vec![],
            launch_args: String::new(), expected_build_id: None, compat_status: CompatStatus::CatalogOnly,
            compat_note_es: String::new(), compat_note_en: String::new(), changelog: vec![], presets: vec![],
            hide_in_sidebar: false, game_hotkeys_disabled: false,
        };
        let mut old_hp = starter_mods_for("steam-3764200")[0].clone();
        old_hp.name_en = "Unlimited Health".into();
        old_hp.kind = ModKind::Toggle { enabled: true };
        g.mods.push(old_hp);
        let mut custom = starter_mods_for("steam-3764200")[1].clone();
        custom.id = "mod-42".into(); custom.name_es = "Mi mod".into();
        g.mods.push(custom);
        assert!(merge_real_mods_into_game(&mut g, 3764200));
        assert_eq!(g.mods.len(), 30);
        assert!(g.mods.iter().any(|m| m.id == "mod-42" && m.name_es == "Mi mod"));
        let hp = g.mods.iter().find(|m| m.name_en == "Unlimited Health").unwrap();
        assert!(matches!(hp.kind, ModKind::Toggle { enabled: true }));
        assert!(!merge_real_mods_into_game(&mut g, 3764200));
    }
}
