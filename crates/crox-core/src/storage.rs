use std::fs;
use std::path::{Path, PathBuf};

use crate::catalog::default_state;
use crate::model::AppState;

/// Returns `%APPDATA%\Crox\state.json` on Windows (or platform equivalent).
pub fn state_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Crox")
        .join("state.json")
}

pub fn load_state() -> AppState {
    load_state_from(&state_path())
}

pub fn load_state_from(path: &Path) -> AppState {
    match fs::read_to_string(path) {
        Ok(raw) => match serde_json::from_str::<AppState>(&raw) {
            Ok(mut state) => {
                if state.catalog_rev < 3 {
                    // Older releases seeded storefront templates as if they were installed.
                    // Keep only user-added .exe entries; the live library scan will repopulate
                    // whatever Steam and Epic actually have installed right now.
                    state.games.retain(|g| g.id.starts_with("custom-"));
                    state.catalog_rev = 3;
                }
                state
            }
            Err(_) => default_state(),
        },
        Err(_) => default_state(),
    }
}

/// Atomic save: write temp file then rename so state never corrupts on crash.
pub fn save_state(state: &AppState) -> Result<PathBuf, String> {
    let path = state_path();
    save_state_to(state, &path)?;
    Ok(path)
}

pub fn save_state_to(state: &AppState, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
    }
    let json = serde_json::to_string_pretty(state).map_err(|e| format!("serialize failed: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("write temp failed: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("rename failed: {e}"))?;
    Ok(())
}

pub fn export_json(state: &AppState, dest: &Path) -> Result<(), String> {
    save_state_to(state, dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_atomic_persistence() {
        let dir = std::env::temp_dir().join(format!("crox-storage-test-{}", std::process::id()));
        let file = dir.join("state.json");
        let mut st = default_state();
        st.boost_balance = 42;
        save_state_to(&st, &file).expect("save should succeed");
        let loaded = load_state_from(&file);
        assert_eq!(loaded.boost_balance, 42);
        assert_eq!(loaded.games.len(), st.games.len());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_legacy_catalog_without_losing_custom_games_and_settings() {
        let dir = std::env::temp_dir().join(format!("crox-storage-migrate-{}", std::process::id()));
        let file = dir.join("state.json");
        let mut st = default_state();
        st.catalog_rev = 0;
        st.boost_balance = 77;
        let mut custom = crate::catalog::curated_catalog()[0].clone();
        custom.id = "custom-legacy".into();
        custom.steam_app_id = None;
        custom.external_id = None;
        custom.title = "Mi juego local".into();
        st.games = vec![custom];
        save_state_to(&st, &file).expect("save should succeed");
        let loaded = load_state_from(&file);
        assert_eq!(loaded.catalog_rev, 3);
        assert_eq!(loaded.boost_balance, 77);
        assert_eq!(loaded.games.len(), 1);
        assert!(loaded.games.iter().any(|g| g.id == "custom-legacy"));
        assert!(!loaded.games.iter().any(|g| g.steam_app_id.is_some()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn default_state_does_not_seed_uninstalled_games() {
        let st = default_state();
        assert!(st.games.is_empty());
        assert_eq!(st.catalog_rev, 3);
    }

    #[test]
    fn migrates_v11_seeded_games_and_keeps_custom_entries() {
        let dir = std::env::temp_dir().join(format!("crox-storage-migrate-v11-{}", std::process::id()));
        let file = dir.join("state.json");
        let mut st = default_state();
        st.catalog_rev = 2;
        let mut seeded = crate::catalog::curated_catalog()[0].clone();
        seeded.steam_app_id = Some(2050650);
        let mut custom = seeded.clone();
        custom.id = "custom-mine".into();
        custom.steam_app_id = None;
        custom.external_id = None;
        st.games = vec![seeded, custom];
        save_state_to(&st, &file).expect("save should succeed");
        let loaded = load_state_from(&file);
        assert_eq!(loaded.catalog_rev, 3);
        assert_eq!(loaded.games.len(), 1);
        assert_eq!(loaded.games[0].id, "custom-mine");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn wand_113_settings_fields_default_on_legacy_json() {
        let raw = r#"{"catalog_rev":3,"settings":{"language":"Es"}}"#;
        let parsed: AppState = serde_json::from_str(raw).expect("legacy json should deserialize");
        assert_eq!(parsed.settings.mod_volume, 50);
        assert_eq!(parsed.settings.capture_quality, "1080p60");
        assert!(!parsed.settings.capture_mic);
        assert!(!parsed.settings.cloud_storage_enabled);
        assert_eq!(parsed.settings.cloud_upload_mode, "on_close");
        assert!(parsed.settings.keep_local_after_upload);
        assert!(parsed.settings.notify_game_launch);
        assert!(parsed.settings.notify_new_games);
    }
}
