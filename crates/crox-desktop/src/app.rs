use std::collections::HashSet;
use std::time::{Duration, Instant};

use chrono::Local;
use crox_core::catalog::{
    curated_catalog, epic_game_from_scan, gog_game_from_scan, starter_mods_for,
    steam_game_from_scan, xbox_game_from_scan,
};
use crox_core::model::{
    AppState, ClipEntry, CompatStatus, Game, GameFeatures, Language, ModCategory, ModEntry,
    ModKind, ModPreset, SessionRecord,
};
use crox_core::storage::{load_state, save_state, state_path};
use crox_core::theme::ThemePalette;
use crox_core::{SafeLocalBackend, TrainerBackend, WandTheme};
use crox_process::{
    detect_installed_av_products, discover_epic_games, discover_gog_games, discover_steam_games,
    discover_steam_manifests, discover_xbox_games, find_running_by_name, launch_executable_with_args,
    launch_steam_game_with_args, play_cue, probe_hardware, read_system_telemetry, scan_capture_files,
    scan_processes, AudioCue, CaptureFile, EpicGame, GogGame, HardwareProbe, NativeRuntime,
    ProcessInfo, SteamGame, SystemTelemetry, XboxGame,
};
use egui::{Color32, CornerRadius, Stroke};

use crate::local_backend::{BackendSnapshot, LocalBackend};
use crate::remote_server::{local_lan_ip, RemoteCommand, RemoteModItem, RemoteServer, RemoteSnapshot};
use crate::art::ArtCache;
use crate::ui;

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Route {
    Home,
    Library,
    Queue,
    Game(String),
    Maps,
    Clips,
    Overlay,
    Processes,
    Architecture,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameTab {
    Customize,
    Map,
    Clips,
    Tools,
    Sessions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryFilter {
    All,
    Favorites,
    Installed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryLayout {
    Grid,
    List,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Rank,
    Name,
}

/// Criterio de ordenación/filtrado de la lista "Mis juegos" de la barra lateral (paridad Wand).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarSort {
    /// Orden curado de Crox (ranking) y después alfabético.
    #[default]
    Default,
    /// Jugados recientemente: primero los que aparecen en el historial de sesiones más reciente.
    Recent,
    /// Alfabético (A–Z).
    Alpha,
    /// Más mods primero.
    MostMods,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    General,
    Personalization,
    Highlights,
    Sessions,
    Accessibility,
    Account,
    Notifications,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountSub {
    Profile,
    Billing,
    Password,
}

pub struct ActiveSession {
    pub game_id: String,
    pub started_at: Instant,
    pub started_label: String,
}

pub struct Toast {
    pub text: String,
    pub is_error: bool,
    pub started_at: Instant,
    pub expires_at: Instant,
}

/// Result of one live reconciliation between installed storefront manifests and Crox's state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LibrarySync {
    pub steam: usize,
    pub epic: usize,
    pub gog: usize,
    pub xbox: usize,
    pub total: usize,
    pub added: usize,
    pub removed: usize,
}

const LIBRARY_ACCENTS: [[u8; 3]; 8] = [
    [231, 255, 12], [65, 230, 239], [3, 245, 112], [255, 103, 10],
    [148, 85, 253], [255, 143, 163], [56, 182, 255], [255, 192, 77],
];

/// Reconciles Crox's in-memory library with real Steam and Epic Games installs.
/// - keeps profile edits/mods/favorites for titles that remain installed
/// - adds newly installed titles automatically
/// - removes titles that disappeared from both storefronts (custom .exe games are untouched)

/// Orden visual de Wand 12.82.0: biblioteca, barra lateral e inicio comparten esta secuencia.
pub fn wand_display_rank(app_id: Option<u32>) -> usize {
    match app_id {
        Some(287290) => 0, Some(3764200) => 1, Some(2050650) => 2, Some(2531310) => 3,
        Some(3378960) => 4, Some(2373990) => 5, Some(2246340) => 6, Some(2515020) => 7,
        Some(2651280) => 8, Some(1196590) => 9, Some(2909400) => 10, Some(1030840) => 11,
        Some(1817190) => 12, Some(570) => 20, Some(4126040) => 21, _ => 100,
    }
}
pub fn reconcile_library_state(
    state: &mut AppState,
    steam: &[SteamGame],
    epic: &[EpicGame],
    gog: &[GogGame],
    xbox: &[XboxGame],
) -> LibrarySync {
    let curated = curated_catalog();
    let installed_steam: HashSet<u32> = steam.iter().map(|s| s.app_id).collect();
    let installed_epic: HashSet<String> = epic.iter().map(|e| format!("epic:{}", e.app_name)).collect();
    let installed_gog: HashSet<String> = gog.iter().map(|e| format!("gog:{}", e.game_id)).collect();
    let installed_xbox: HashSet<String> = xbox.iter().map(|e| format!("xbox:{}", e.package_id)).collect();
    let before = state.games.len();
    state.games.retain(|g| {
        if g.id.starts_with("custom-") {
            return true;
        }
        match (g.steam_app_id, g.external_id.as_deref()) {
            (Some(id), _) => installed_steam.contains(&id),
            (None, Some(ext)) => {
                installed_epic.contains(ext) || installed_gog.contains(ext) || installed_xbox.contains(ext)
            }
            _ => false,
        }
    });
    let removed = before.saturating_sub(state.games.len());
    // Preserve curated ordering on first sync, then append any other installed Steam titles.
    let mut ordered: Vec<&SteamGame> = Vec::new();
    for cg in curated.iter() {
        if let Some(id) = cg.steam_app_id {
            if let Some(sg) = steam.iter().find(|s| s.app_id == id) {
                ordered.push(sg);
            }
        }
    }
    for sg in steam {
        if !ordered.iter().any(|s| s.app_id == sg.app_id) {
            ordered.push(sg);
        }
    }

    let mut added = 0usize;
    for (i, sg) in ordered.iter().enumerate() {
        if let Some(g) = state.games.iter_mut().find(|g| g.steam_app_id == Some(sg.app_id)) {
            // Profiles saved by older releases carry placeholder mods: upgrade curated titles
            // to the real trainer metadata while preserving user-made mods and toggle values.
            if crox_core::real_trainers::real_mods_for_steam_app(sg.app_id).is_some() {
                crox_core::real_trainers::merge_real_mods_into_game(g, sg.app_id);
            } else {
                // Unsupported Steam titles have no injectable trainer: drop legacy placeholder mods.
                g.mods.retain(|m| m.id.starts_with("mod-"));
            }
            g.platform = "Steam".into();
            g.install_dir = Some(sg.install_dir.to_string_lossy().to_string());
            g.size_bytes = sg.size_bytes;
            if !sg.exe_name.is_empty() {
                g.exe_name = sg.exe_name.clone();
            }
            if let Some(ep) = &sg.exe_path {
                g.custom_exe_path = Some(ep.to_string_lossy().to_string());
                g.verified = ep.is_file();
            }
            if !sg.build_id.is_empty() {
                g.version = format!("build {}", sg.build_id);
            }
        } else {
            let accent = LIBRARY_ACCENTS[(i + state.games.len()) % LIBRARY_ACCENTS.len()];
            let new_game = steam_game_from_scan(
                &curated,
                sg.app_id,
                &sg.name,
                &sg.install_dir.to_string_lossy(),
                &sg.exe_name,
                sg.exe_path.as_ref().map(|p| p.to_string_lossy()).as_deref(),
                sg.size_bytes,
                &sg.build_id,
                accent,
            );
            state.games.push(new_game);
            added += 1;
        }
    }

    for (i, eg) in epic.iter().enumerate() {
        let ext_id = format!("epic:{}", eg.app_name);
        if let Some(g) = state.games.iter_mut().find(|g| g.external_id.as_deref() == Some(ext_id.as_str())) {
            g.platform = "Epic Games".into();
            g.title = eg.display_name.clone();
            g.install_dir = Some(eg.install_dir.to_string_lossy().to_string());
            g.size_bytes = eg.size_bytes;
            if !eg.exe_name.is_empty() {
                g.exe_name = eg.exe_name.clone();
            }
            if let Some(ep) = &eg.exe_path {
                g.custom_exe_path = Some(ep.to_string_lossy().to_string());
                g.verified = ep.is_file();
            }
            if !eg.version.is_empty() {
                g.version = eg.version.clone();
            }
        } else {
            let accent = LIBRARY_ACCENTS[(i + state.games.len() + 3) % LIBRARY_ACCENTS.len()];
            let new_game = epic_game_from_scan(
                &eg.app_name,
                &eg.display_name,
                &eg.install_dir.to_string_lossy(),
                &eg.exe_name,
                eg.exe_path.as_ref().map(|p| p.to_string_lossy()).as_deref(),
                eg.size_bytes,
                &eg.version,
                accent,
            );
            state.games.push(new_game);
            added += 1;
        }
    }

    for (i, gg) in gog.iter().enumerate() {
        let ext_id = format!("gog:{}", gg.game_id);
        if let Some(g) = state.games.iter_mut().find(|g| g.external_id.as_deref() == Some(ext_id.as_str())) {
            g.platform = "GOG Galaxy".into();
            g.title = gg.display_name.clone();
            g.install_dir = Some(gg.install_dir.to_string_lossy().to_string());
            if !gg.exe_name.is_empty() { g.exe_name = gg.exe_name.clone(); }
            if let Some(ep) = &gg.exe_path {
                g.custom_exe_path = Some(ep.to_string_lossy().to_string());
                g.verified = ep.is_file();
            }
            if !gg.version.is_empty() { g.version = gg.version.clone(); }
        } else {
            let accent = LIBRARY_ACCENTS[(i + state.games.len() + 5) % LIBRARY_ACCENTS.len()];
            state.games.push(gog_game_from_scan(
                &gg.game_id, &gg.display_name, &gg.install_dir.to_string_lossy(),
                &gg.exe_name, gg.exe_path.as_ref().map(|p| p.to_string_lossy()).as_deref(),
                gg.size_bytes, &gg.version, accent,
            ));
            added += 1;
        }
    }

    for (i, xg) in xbox.iter().enumerate() {
        let ext_id = format!("xbox:{}", xg.package_id);
        if let Some(g) = state.games.iter_mut().find(|g| g.external_id.as_deref() == Some(ext_id.as_str())) {
            g.platform = "Xbox / Game Pass".into();
            g.title = xg.display_name.clone();
            g.install_dir = Some(xg.install_dir.to_string_lossy().to_string());
            if !xg.exe_name.is_empty() { g.exe_name = xg.exe_name.clone(); }
            if let Some(ep) = &xg.exe_path {
                g.custom_exe_path = Some(ep.to_string_lossy().to_string());
                g.verified = ep.is_file();
            }
            if !xg.version.is_empty() { g.version = xg.version.clone(); }
        } else {
            let accent = LIBRARY_ACCENTS[(i + state.games.len() + 2) % LIBRARY_ACCENTS.len()];
            state.games.push(xbox_game_from_scan(
                &xg.package_id, &xg.display_name, &xg.install_dir.to_string_lossy(),
                &xg.exe_name, xg.exe_path.as_ref().map(|p| p.to_string_lossy()).as_deref(),
                xg.size_bytes, &xg.version, accent,
            ));
            added += 1;
        }
    }

    for g in &mut state.games {
        crox_core::real_trainers::apply_compat_metadata(g);
    }

    // Pins are pruned only after the current library is known, so pins belonging to
    // games that are present on disk survive the very first scan.
    let live_ids: HashSet<String> = state.games.iter().map(|g| g.id.clone()).collect();
    state.map_pins.retain(|p| live_ids.contains(&p.game_id));

    LibrarySync {
        steam: steam.len(),
        epic: epic.len(),
        gog: gog.len(),
        xbox: xbox.len(),
        total: steam.len() + epic.len() + gog.len() + xbox.len(),
        added,
        removed,
    }
}

pub struct CroxApp {
    pub state: AppState,
    pub art: ArtCache,
    pub backend: SafeLocalBackend,
    /// Motor real de memoria (API de Windows, perfiles propios verificados).
    /// `backend` queda solo como estado informativo legado.
    pub runtime: NativeRuntime,
    /// Evita reintentar cada frame una conexión que ya falló en esta sesión.
    pub runtime_attach_blocked: bool,
    pub runtime_attach_retry: Instant,
    pub route: Route,
    pub game_tab: GameTab,
    pub history: Vec<Route>,
    pub history_idx: usize,
    pub hero_index: usize,
    /// One-shot horizontal scroll target for the home hero carousel (pixels).
    pub hero_scroll_to: Option<f32>,
    /// Current animated hero offset and the animation envelope (from, to, start).
    pub hero_offset: f32,
    pub hero_anim_from: f32,
    pub hero_anim_to: f32,
    pub hero_anim_started: Option<Instant>,
    /// Wand-style command palette opened from the top bar search pill.
    pub show_search_overlay: bool,
    pub search_selected: usize,
    /// Fade-in timestamp used when switching routes (respects animation settings).
    pub route_fade_started: Instant,
    /// Pantalla de carga inicial estilo Wand (se puede omitir con CROX_SKIP_SPLASH=1).
    pub splash_started: Instant,
    pub search_query: String,
    /// Independent search box for the Biblioteca screen (Wand parity 1.8).
    pub library_search: String,
    pub process_search: String,
    pub library_filter: LibraryFilter,
    pub library_layout: LibraryLayout,
    pub sort_order: SortOrder,
    pub selected_category: Option<ModCategory>,
    pub pinned_only: bool,
    pub selected_map_game: String,
    pub selected_pin_id: Option<String>,
    /// Búsqueda y navegación (zoom/arrastre) del mapa interactivo.
    pub map_search: String,
    pub map_zoom: f32,
    pub map_pan: egui::Vec2,
    pub map_explorer: bool,
    pub map_gallery_search: String,
    pub map_gallery_filter: u8,
    pub map_gallery_sort: u8,
    pub map_gallery_list: bool,
    pub map_mode_filter: u8,
    pub map_hide_all: bool,
    pub map_selected_map: usize,
    pub map_hidden_cats: HashSet<String>,
    pub map_selected_poi: Option<String>,
    pub pulse_tab: u8,
    pub pulse_filter: u8,
    pub pulse_voted: HashSet<String>,
    pub clips_search: String,
    pub clips_favorites_only: bool,
    pub clips_group_by_game: bool,
    pub clips_grid_view: bool,
    pub clips_features_open: bool,
    pub clips_sort_recent: bool,
    pub clips_community_preview: Option<usize>,
    pub clips_local_preview: Option<String>,
    pub clip_tier_filter: Option<char>,
    pub capture_files: Vec<CaptureFile>,
    pub active_session: Option<ActiveSession>,
    pub capturing_hotkey: Option<(String, String)>,
    /// Currently open mod information card (yellow i badge in the mod list).
    pub mod_info_id: Option<String>,
    pub game_mod_search: String,
    pub custom_exe_draft: String,
    pub new_game_title: String,
    pub new_game_exe: String,
    pub new_game_path: String,
    pub new_mod_name: String,
    pub new_mod_hotkey: String,
    pub new_mod_cat: ModCategory,
    pub new_mod_is_numeric: bool,
    pub show_add_mod_modal: bool,
    pub show_remote_modal: bool,
    pub show_add_game_modal: bool,
    pub show_pro_modal: bool,
    pub show_profile_menu: bool,
    pub show_settings_overlay: bool,
    pub show_lua_console: bool,
    pub show_diagnostics_modal: bool,
    pub show_presets_modal: bool,
    pub show_launch_options_modal: bool,
    pub show_changelog_modal: bool,
    pub preset_name_draft: String,
    pub launch_args_draft: String,
    pub gog_count: usize,
    pub xbox_count: usize,
    pub window_offscreen_recovered: bool,
    pub lua: crox_process::LuaEngine,
    pub lua_source: String,
    pub lua_output: String,
    pub lua_last_ok: bool,
    pub settings_section: SettingsSection,
    pub settings_account_expanded: bool,
    pub settings_account_sub: AccountSub,
    pub store_appid: Option<u32>,
    pub remote_server: Option<RemoteServer>,
    pub local_backend: Option<LocalBackend>,
    pub hardware_probe: HardwareProbe,
    pub av_rx: Option<std::sync::mpsc::Receiver<Vec<String>>>,
    pub last_backend_sync: Instant,
    pub notif_history: Vec<String>,
    pub lan_ip: String,
    pub processes: Vec<ProcessInfo>,
    pub telemetry: SystemTelemetry,
    pub steam_count: usize,
    pub last_scan: Instant,
    pub last_library_check: Instant,
    pub toast: Option<Toast>,
    pub dirty: bool,
    pub last_save: Instant,
    pub applied_theme: Option<WandTheme>,
    pub startup_synced: Option<(bool, bool)>,
    pub start_minimized_pending: bool,
    /// Popover de ayuda del botón "?" de la barra superior.
    pub show_help_menu: bool,
    /// Tarjeta flotante "Aplicación Remote PRO" del botón de dispositivos.
    pub show_remote_pro_card: bool,
    /// Popover de notificaciones del botón de reloj (alarm).
    pub show_notifications_popover: bool,
    /// Menú de ordenación y filtros de la barra lateral (botón swap_vert de MIS JUEGOS).
    pub show_sidebar_sort_menu: bool,
    pub sidebar_sort: SidebarSort,
    pub sidebar_favorites_only: bool,
    pub sidebar_hide_incompatible: bool,
}

impl CroxApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::install_fonts(&cc.egui_ctx);
        let mut state = load_state();
        // 1.5 y anteriores traían una cola local de 4 elementos de demostración. En 1.6
        // estrenamos la cola Pulse con los títulos y votos que muestra la pantalla comunitaria.
        if state.queue.len() == 4 && state.queue.first().map(|q| q.id == "q-1").unwrap_or(false) {
            state.queue = crox_core::catalog::default_state().queue;
        }
        // Crox 1.4 y anteriores marcaban ON los interruptores solo en el estado local, sin
        // escribir en el juego. Al arrancar 1.5 ningún parche está aplicado todavía: se
        // limpian esos ON fantasma para que la UI refleje la memoria real desde el inicio.
        let mut phantom_on = 0usize;
        for game in &mut state.games {
            for m in &mut game.mods {
                if let ModKind::Toggle { enabled } = &mut m.kind {
                    if *enabled { *enabled = false; phantom_on += 1; }
                }
            }
        }
        let initial_sync = reconcile_library_state(
            &mut state,
            &discover_steam_games(),
            &discover_epic_games(),
            &discover_gog_games(),
            &discover_xbox_games(),
        );
        let steam_count = initial_sync.total;
        let capture_files = scan_capture_files(&state.settings.capture_folder);
        let selected_map_game = state
            .games
            .iter()
            .find(|g| g.features.map)
            .map(|g| g.id.clone())
            .unwrap_or_default();
        let processes = scan_processes();
        let telemetry = read_system_telemetry();
        let hardware_probe = probe_hardware(Vec::new());
        let (av_tx, av_rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = av_tx.send(detect_installed_av_products());
        });
        let initial_theme = state.settings.theme;
        let lan_ip = local_lan_ip();
        let art = ArtCache::load(&cc.egui_ctx);
        let initial_theme_auto_start = state.settings.auto_start;
        let initial_theme_start_min = state.settings.start_minimized;
        let mut app = Self {
            state,
            art,
            backend: SafeLocalBackend::default(),
            runtime: NativeRuntime::new(),
            runtime_attach_blocked: false,
            runtime_attach_retry: Instant::now(),
            route: Route::Home,
            game_tab: GameTab::Customize,
            history: vec![Route::Home],
            history_idx: 0,
            hero_index: 0,
            hero_scroll_to: None,
            hero_offset: 0.0,
            hero_anim_from: 0.0,
            hero_anim_to: 0.0,
            hero_anim_started: None,
            show_search_overlay: false,
            search_selected: 0,
            route_fade_started: Instant::now(),
            splash_started: Instant::now(),
            search_query: String::new(),
            library_search: String::new(),
            process_search: String::new(),
            library_filter: LibraryFilter::All,
            library_layout: LibraryLayout::Grid,
            sort_order: SortOrder::Rank,
            selected_category: None,
            pinned_only: false,
            selected_map_game,
            selected_pin_id: None,
                map_search: String::new(),
            map_zoom: 1.0,
            map_pan: egui::Vec2::ZERO,
                map_explorer: false,
            map_gallery_search: String::new(),
            map_gallery_filter: 0,
            map_gallery_sort: 0,
            map_gallery_list: false,
            map_mode_filter: 0,
            map_hide_all: false,
            map_selected_map: 0,
            map_hidden_cats: HashSet::new(),
            map_selected_poi: None,
            pulse_tab: 0,
            pulse_filter: 0,
            pulse_voted: HashSet::new(),
            clips_search: String::new(),
            clips_favorites_only: false,
            clips_group_by_game: false,
            clips_grid_view: true,
            clips_features_open: true,
            clips_sort_recent: true,
            clips_community_preview: None,
            clips_local_preview: None,
                        clip_tier_filter: None,
            capture_files,
            active_session: None,
            capturing_hotkey: None,
        mod_info_id: None,
            game_mod_search: String::new(),
            custom_exe_draft: String::new(),
            new_game_title: String::new(),
            new_game_exe: String::new(),
            new_game_path: String::new(),
            new_mod_name: String::new(),
            new_mod_hotkey: "F6".into(),
            new_mod_cat: ModCategory::Player,
            new_mod_is_numeric: false,
            show_add_mod_modal: false,
            show_remote_modal: false,
            show_add_game_modal: false,
            show_pro_modal: false,
            show_profile_menu: false,
            show_settings_overlay: false,
            show_lua_console: false,
            show_diagnostics_modal: false,
            show_presets_modal: false,
            show_launch_options_modal: false,
            show_changelog_modal: false,
            preset_name_draft: String::new(),
            launch_args_draft: String::new(),
            gog_count: initial_sync.gog,
            xbox_count: initial_sync.xbox,
            window_offscreen_recovered: std::env::var("CROX_WINDOW_RECOVERED").is_ok(),
            lua: crox_process::LuaEngine::new().expect("inicializar Lua 5.4 embebido"),
            lua_source: "-- Sandbox Lua 5.4 de Crox. Prueba: return 21 * 2\nreturn 21 * 2".to_string(),
            lua_output: String::new(),
            lua_last_ok: true,
            settings_section: SettingsSection::General,
            settings_account_expanded: false,
            settings_account_sub: AccountSub::Profile,
            store_appid: None,
            remote_server: None,
            local_backend: None,
            hardware_probe,
            av_rx: Some(av_rx),
            last_backend_sync: Instant::now(),
            notif_history: Vec::new(),
            lan_ip,
            processes,
            telemetry,
            steam_count,
            last_scan: Instant::now(),
            last_library_check: Instant::now(),
            toast: None,
            dirty: true,
            last_save: Instant::now(),
            applied_theme: None,
            startup_synced: Some((initial_theme_auto_start, initial_theme_start_min)),
            start_minimized_pending: std::env::args().any(|a| a == "--minimized"),
            show_help_menu: false,
            show_remote_pro_card: false,
            show_notifications_popover: false,
            show_sidebar_sort_menu: false,
            sidebar_sort: SidebarSort::Default,
            sidebar_favorites_only: false,
            sidebar_hide_incompatible: true,
        };
        app.apply_theme(&cc.egui_ctx, initial_theme);
        if phantom_on > 0 {
            app.mark_dirty();
            app.notify(format!("Crox 1.5: {phantom_on} mods aparecían como ON sin estar aplicados; se han restablecido a OFF. Actívalos dentro de una sesión con motor real."), false);
        }
        if app.state.settings.remote_server_enabled {
            app.start_remote_server();
        }
        let initial_snap = app.build_backend_snapshot();
        app.local_backend = LocalBackend::start(initial_snap).ok();
        app.apply_qa_view();
        app
    }

    /// Hook opcional de QA (`CROX_QA_VIEW=...`) para capturas automáticas deterministas.
    fn apply_qa_view(&mut self) {
        let Ok(view) = std::env::var("CROX_QA_VIEW") else { return; };
        let v = view.trim().to_lowercase();
        match v.as_str() {
            "home" => { self.route = Route::Home; }
            "library" => { self.route = Route::Library; }
            "maps" => { self.route = Route::Maps; }
            "map:re4" => {
                if let Some(g) = self.state.games.iter().find(|g| g.steam_app_id == Some(2050650)) {
                    self.selected_map_game = g.id.clone();
                    self.map_explorer = true;
                }
                self.route = Route::Maps;
            }
            "clips" => { self.route = Route::Clips; }
            "pulse" => { self.route = Route::Queue; }
            "architecture" => { self.route = Route::Architecture; }
            "pro" => { self.show_pro_modal = true; }
            "profile" => { self.show_profile_menu = true; }
            "help" => { self.show_help_menu = true; }
            "remote" => { self.show_remote_pro_card = true; }
            "notifications" => { self.show_notifications_popover = true; }
            "sidebar:sort" => { self.show_sidebar_sort_menu = true; }
            "library:empty" => { self.route = Route::Library; self.library_search = "zzz-sin-coincidencias".into(); }
            "re2" => {
                if let Some(g) = self.state.games.iter().find(|g| g.steam_app_id == Some(287290)) {
                    self.route = Route::Game(g.id.clone());
                }
            }
            "re4" => {
                if let Some(g) = self.state.games.iter().find(|g| g.steam_app_id == Some(2050650)) {
                    self.route = Route::Game(g.id.clone());
                }
            }
            "mafia" => {
                if let Some(g) = self.state.games.iter().find(|g| g.steam_app_id == Some(1030840)) {
                    self.route = Route::Game(g.id.clone());
                }
            }
            "map:req" => {
                if let Some(g) = self.state.games.iter().find(|g| g.steam_app_id == Some(3764200)) {
                    self.selected_map_game = g.id.clone();
                    self.map_explorer = true;
                }
                self.route = Route::Maps;
            }
            "settings:general" => { self.show_settings_overlay = true; self.settings_section = SettingsSection::General; }
            "settings:personalization" => { self.show_settings_overlay = true; self.settings_section = SettingsSection::Personalization; }
            "settings:highlights" => { self.show_settings_overlay = true; self.settings_section = SettingsSection::Highlights; }
            "settings:sessions" => { self.show_settings_overlay = true; self.settings_section = SettingsSection::Sessions; }
            "settings:accessibility" => { self.show_settings_overlay = true; self.settings_section = SettingsSection::Accessibility; }
            "settings:account:profile" => { self.show_settings_overlay = true; self.settings_section = SettingsSection::Account; self.settings_account_expanded = true; self.settings_account_sub = AccountSub::Profile; }
            "settings:account:billing" => { self.show_settings_overlay = true; self.settings_section = SettingsSection::Account; self.settings_account_expanded = true; self.settings_account_sub = AccountSub::Billing; }
            "settings:account:password" => { self.show_settings_overlay = true; self.settings_section = SettingsSection::Account; self.settings_account_expanded = true; self.settings_account_sub = AccountSub::Password; }
            "settings:notifications" => { self.show_settings_overlay = true; self.settings_section = SettingsSection::Notifications; }
            "re2:map" => {
                if let Some(g) = self.state.games.iter().find(|g| g.steam_app_id == Some(287290)) {
                    self.route = Route::Game(g.id.clone());
                    self.game_tab = GameTab::Map;
                }
            }
            "re2:clips" => {
                if let Some(g) = self.state.games.iter().find(|g| g.steam_app_id == Some(287290)) {
                    self.route = Route::Game(g.id.clone());
                    self.game_tab = GameTab::Clips;
                }
            }
            "re2:suggestions" => {
                if let Some(g) = self.state.games.iter().find(|g| g.steam_app_id == Some(287290)) {
                    self.route = Route::Game(g.id.clone());
                    self.game_tab = GameTab::Tools;
                }
            }
            "re4:map" => {
                if let Some(g) = self.state.games.iter().find(|g| g.steam_app_id == Some(2050650)) {
                    self.route = Route::Game(g.id.clone());
                    self.game_tab = GameTab::Map;
                }
            }
            "lost" => {
                if let Some(g) = self.state.games.iter().find(|g| g.steam_app_id == Some(3378960)) {
                    self.route = Route::Game(g.id.clone());
                }
            }
            "library:list" => { self.route = Route::Library; self.library_layout = LibraryLayout::List; }
            _ => {}
        }
    }

    pub fn rescan_steam(&mut self) {
        let steam = discover_steam_games();
        let epic = discover_epic_games();
        let gog = discover_gog_games();
        let xbox = discover_xbox_games();
        let sync = reconcile_library_state(&mut self.state, &steam, &epic, &gog, &xbox);
        self.steam_count = sync.total;
        self.gog_count = sync.gog;
        self.xbox_count = sync.xbox;
        self.fix_selection_after_library_change();
        self.last_library_check = Instant::now();
        self.mark_dirty();
        self.cue(AudioCue::Execute);
        self.notify(
            format!("Biblioteca escaneada: {} juegos (Steam {} · Epic {} · GOG {} · Xbox {}).", sync.total, sync.steam, sync.epic, sync.gog, sync.xbox),
            false,
        );
    }

    fn fix_selection_after_library_change(&mut self) {
        if self.selected_map_game.is_empty() || self.state.find_game(&self.selected_map_game).is_none() {
            self.selected_map_game = self.state.games.iter().find(|g| g.features.map).map(|g| g.id.clone()).unwrap_or_default();
        }
        if let Route::Game(ref id) = self.route.clone() {
            if self.state.find_game(id).is_none() {
                self.route = Route::Home;
                self.history.push(Route::Home);
                self.history_idx = self.history.len() - 1;
            }
        }
        if self.store_appid.is_some() {
            if let Some(app_id) = self.store_appid {
                if self.state.games.iter().any(|g| g.steam_app_id == Some(app_id)) {
                    self.store_appid = None;
                }
            }
        }
    }

    /// Cheap periodic watcher: manifest files only; a full exe scan runs only when the set changes.
    fn refresh_library_if_changed(&mut self) {
        let manifests = discover_steam_manifests();
        let epic = discover_epic_games();
        let gog = discover_gog_games();
        let xbox = discover_xbox_games();
        let installed_steam: HashSet<u32> = manifests.iter().map(|s| s.app_id).collect();
        let current_steam: HashSet<u32> = self.state.games.iter().filter_map(|g| g.steam_app_id).collect();
        let mut installed_ext: HashSet<String> = epic.iter().map(|e| format!("epic:{}", e.app_name)).collect();
        installed_ext.extend(gog.iter().map(|e| format!("gog:{}", e.game_id)));
        installed_ext.extend(xbox.iter().map(|e| format!("xbox:{}", e.package_id)));
        let current_ext: HashSet<String> = self.state.games.iter().filter_map(|g| g.external_id.clone()).collect();
        if installed_steam != current_steam || installed_ext != current_ext {
            let steam = discover_steam_games();
            let sync = reconcile_library_state(&mut self.state, &steam, &epic, &gog, &xbox);
            self.steam_count = sync.total;
            self.gog_count = sync.gog;
            self.xbox_count = sync.xbox;
            self.fix_selection_after_library_change();
            self.mark_dirty();
            if sync.added > 0 || sync.removed > 0 {
                self.cue(if sync.added > 0 { AudioCue::Enable } else { AudioCue::Disable });
                self.notify(
                    format!("Biblioteca actualizada: {} juegos ({} añadidos, {} retirados).", sync.total, sync.added, sync.removed),
                    false,
                );
            }
        }
    }

    /// Owned titles open their detail view; unowned featured games open the store preview modal.
    pub fn open_store_or_game(&mut self, app_id: u32) {
        if let Some(game) = self.state.games.iter().find(|g| g.steam_app_id == Some(app_id)) {
            let id = game.id.clone();
            self.navigate(Route::Game(id));
        } else {
            self.store_appid = Some(app_id);
        }
    }

    pub fn refresh_captures(&mut self) {
        self.capture_files = scan_capture_files(&self.state.settings.capture_folder);
    }

    pub fn cue(&self, cue: AudioCue) {
        play_cue(self.state.settings.sound_pack.label(), cue, self.state.settings.sound_enabled);
    }

    pub fn palette(&self) -> ThemePalette {
        self.state.settings.theme.palette()
    }

    pub fn layout(&self, ctx: &egui::Context) -> ui::LayoutProfile {
        let s = ctx.screen_rect();
        ui::layout_profile(s.width(), s.height())
    }

    /// True when Wand-style transitions are allowed (Personalización → Efectos y animaciones,
    /// also honours Accesibilidad → Reducir movimiento).
    pub fn motion_enabled(&self) -> bool {
        self.state.settings.animations_enabled && !self.state.settings.reduce_motion
    }

    pub fn animate_hero_to(&mut self, offset: f32) {
        if self.motion_enabled() {
            self.hero_anim_from = self.hero_offset;
            self.hero_anim_to = offset;
            self.hero_anim_started = Some(Instant::now());
        } else {
            self.hero_anim_started = None;
            self.hero_offset = offset;
            self.hero_scroll_to = Some(offset);
        }
    }

    pub fn lang(&self) -> Language {
        self.state.settings.language
    }

    pub fn c(rgb: [u8; 3]) -> Color32 {
        Color32::from_rgb(rgb[0], rgb[1], rgb[2])
    }

    pub fn apply_theme(&mut self, ctx: &egui::Context, theme: WandTheme) {
        let p = theme.palette();
        let mut v = if p.is_light { egui::Visuals::light() } else { egui::Visuals::dark() };
        v.panel_fill = Self::c(p.canvas);
        v.window_fill = Self::c(p.surface);
        v.faint_bg_color = Self::c(p.surface_alt);
        v.extreme_bg_color = Self::c(p.canvas);
        v.override_text_color = Some(Self::c(p.text_primary));
        v.selection.bg_fill = Self::c(p.accent_soft);
        v.selection.stroke = Stroke::new(1.0_f32, Self::c(p.accent));
        v.window_stroke = Stroke::new(1.0_f32, Self::c(p.border));
        v.window_corner_radius = CornerRadius::same(12);
        v.widgets.noninteractive.bg_fill = Self::c(p.surface);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Self::c(p.border));
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, Self::c(p.text_primary));
        v.widgets.inactive.bg_fill = Self::c(p.surface_alt);
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Self::c(p.border));
        v.widgets.inactive.corner_radius = CornerRadius::same(8);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Self::c(p.text_primary));
        v.widgets.hovered.bg_fill = Self::c(p.surface_hover);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Self::c(p.accent));
        v.widgets.hovered.corner_radius = CornerRadius::same(8);
        v.widgets.active.bg_fill = Self::c(p.accent_soft);
        v.widgets.active.bg_stroke = Stroke::new(1.0_f32, Self::c(p.accent));
        ctx.set_visuals(v);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        ctx.set_style(style);
        self.applied_theme = Some(theme);
    }

    pub fn navigate(&mut self, next: Route) {
        if self.route == next {
            return;
        }
        if let Route::Game(ref id) = next {
            if let Some(g) = self.state.find_game(id) {
                self.custom_exe_draft = g.custom_exe_path.clone().unwrap_or_default();
            }
            self.selected_category = None;
            self.pinned_only = false;
            self.game_tab = GameTab::Customize;
            self.game_mod_search.clear();
        }
        if matches!(next, Route::Clips) {
            self.refresh_captures();
        }
        self.history.truncate(self.history_idx + 1);
        self.history.push(next.clone());
        self.history_idx = self.history.len() - 1;
        self.show_search_overlay = false;
        self.search_query.clear();
        self.search_selected = 0;
        self.route_fade_started = Instant::now();
        self.route = next;
    }

    pub fn go_back(&mut self) {
        if self.history_idx > 0 {
            self.history_idx -= 1;
            self.route = self.history[self.history_idx].clone();
            self.show_search_overlay = false;
            self.route_fade_started = Instant::now();
        }
    }

    pub fn go_forward(&mut self) {
        if self.history_idx + 1 < self.history.len() {
            self.history_idx += 1;
            self.route = self.history[self.history_idx].clone();
        }
    }

    pub fn notify(&mut self, text: impl Into<String>, is_error: bool) {
        // Errores siempre visibles; avisos informativos respetan el interruptor de Notificaciones.
        if !is_error && !self.state.settings.notifications_enabled {
            return;
        }
        if is_error { self.cue(AudioCue::Error); }
        let msg: String = text.into();
        self.notif_history.insert(0, msg.clone());
        self.notif_history.truncate(30);
        self.toast = Some(Toast {
            text: msg,
            is_error,
            started_at: Instant::now(),
            expires_at: Instant::now() + Duration::from_secs(4),
        });
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn refresh_processes(&mut self) {
        self.processes = scan_processes();
        self.telemetry = read_system_telemetry();
        self.last_scan = Instant::now();
    }

    pub fn running_pid_for(&self, exe_name: &str) -> Option<u32> {
        find_running_by_name(&self.processes, exe_name).map(|p| p.pid)
    }

    pub fn active_game_for_remote(&self) -> Option<&Game> {
        if let Some(ref s) = self.active_session {
            return self.state.find_game(&s.game_id);
        }
        if let Route::Game(ref id) = self.route {
            return self.state.find_game(id);
        }
        self.state.games.first()
    }

    pub fn build_remote_snapshot(&self) -> RemoteSnapshot {
        let Some(g) = self.active_game_for_remote() else {
            return RemoteSnapshot { pin: self.state.settings.remote_pin.clone(), ..Default::default() };
        };
        RemoteSnapshot {
            pin: self.state.settings.remote_pin.clone(),
            game_id: g.id.clone(),
            game_title: g.title.clone(),
            mods: g.mods.iter().map(|m| RemoteModItem {
                id: m.id.clone(),
                name: m.name_es.clone(),
                hotkey: m.hotkey.clone(),
                kind: match m.kind {
                    ModKind::Toggle { .. } => "Toggle".into(),
                    ModKind::Numeric { .. } => "Slider".into(),
                    ModKind::Action { .. } => "Action".into(),
                },
                enabled: matches!(m.kind, ModKind::Toggle { enabled: true }),
            }).collect(),
        }
    }

    pub fn start_remote_server(&mut self) {
        if self.remote_server.is_some() { return; }
        let snap = self.build_remote_snapshot();
        match RemoteServer::start(self.state.settings.remote_port, snap) {
            Ok(srv) => {
                self.remote_server = Some(srv);
                self.state.settings.remote_server_enabled = true;
                self.mark_dirty();
                self.cue(AudioCue::Enable);
                self.notify(format!("Servidor Remoto activo en http://{}:{}", self.lan_ip, self.state.settings.remote_port), false);
            }
            Err(e) => {
                self.state.settings.remote_server_enabled = false;
                self.notify(e, true);
            }
        }
    }

    pub fn stop_remote_server(&mut self) {
        if let Some(srv) = self.remote_server.take() {
            srv.stop();
        }
        self.state.settings.remote_server_enabled = false;
        self.mark_dirty();
        self.cue(AudioCue::Disable);
        self.notify("Servidor Remoto detenido.", false);
    }

    /// Launch a title that cannot be modded (Dota 2, Aniimo, …) without attaching any runtime.
    pub fn launch_without_mods(&mut self, game_id: &str) {
        let Some(game) = self.state.find_game(game_id).cloned() else { return };
        self.refresh_processes();
        if self.running_pid_for(&game.exe_name).is_some() {
            self.notify(format!("{} ya se está ejecutando (sin mods).", game.title), false);
            return;
        }
        let mut ok = false;
        if let Some(app_id) = game.steam_app_id {
            if launch_steam_game_with_args(app_id, &game.launch_args).is_ok() {
                ok = true;
                self.notify(format!("Iniciando {} sin mods (Steam AppID {}). Este juego no admite inyección.", game.title, app_id), false);
            }
        }
        if !ok {
            if let Some(path) = game.custom_exe_path.as_deref().filter(|p| !p.trim().is_empty()) {
                match launch_executable_with_args(path, &game.launch_args) {
                    Ok(_) => { ok = true; self.notify(format!("Iniciando {} sin mods.", game.title), false); }
                    Err(e) => { self.notify(e, true); return; }
                }
            }
        }
        if ok {
            let label = Local::now().format("%Y-%m-%d %H:%M").to_string();
            if let Some(g) = self.state.find_game_mut(game_id) { g.last_played = Some(label); }
            self.cue(AudioCue::Execute);
            self.mark_dirty();
        }
    }

    pub fn start_session(&mut self, game_id: &str) {
        let Some(game) = self.state.find_game(game_id).cloned() else { return };
        // Re-escanear procesos antes de buscar el juego: el usuario pudo abrirlo con Steam
        // después de arrancar Crox y la lista en caché tendría hasta 4 s de antigüedad.
        self.refresh_processes();
        let mut pid = self.running_pid_for(&game.exe_name);
        let mut launched_via = String::new();
        if pid.is_none() {
            if let Some(app_id) = game.steam_app_id {
                if launch_steam_game_with_args(app_id, &game.launch_args).is_ok() {
                    launched_via = format!("Steam (AppID {app_id})");
                }
            } else if let Some(path) = game.custom_exe_path.as_deref() {
                if !path.trim().is_empty() {
                    match launch_executable_with_args(path, &game.launch_args) {
                        Ok(spawned_pid) => {
                            pid = Some(spawned_pid);
                            launched_via = format!(".exe (PID {spawned_pid})");
                        }
                        Err(e) => {
                            self.notify(e, true);
                            return;
                        }
                    }
                }
            }
        }
        // El backend local legado se conserva para la UI de arquitectura; el motor real
        // es `runtime` y solo se marca conectado si el proceso y la versión son verificables.
        let _ = self.backend.attach(&game.id, pid);
        self.runtime.detach();
        self.runtime_attach_blocked = false;
        let attach_result = pid.map(|p| self.runtime.attach(p, game.steam_app_id));
        let label = Local::now().format("%Y-%m-%d %H:%M").to_string();
        if let Some(g) = self.state.find_game_mut(&game.id) {
            g.last_played = Some(label.clone());
        }
        self.active_session = Some(ActiveSession {
            game_id: game.id.clone(),
            started_at: Instant::now(),
            started_label: label,
        });
        self.mark_dirty();
        self.cue(AudioCue::Execute);
        if !launched_via.is_empty() {
            self.notify(format!("Lanzando {} vía {} · conectando motor real…", game.title, launched_via), false);
        } else if let Some(res) = attach_result {
            match res {
                Ok(msg) => self.notify(msg, false),
                Err(err) => {
                    // Un juego sin perfil verificado no bloquea la sesión (contadores, clips,
                    // historial), pero se avisa con claridad de que los mods NO se aplicarán.
                    if !launched_via.is_empty() || pid.is_none() { self.runtime_attach_blocked = false; }
                    self.notify(err, true);
                }
            }
        } else {
            self.notify(format!("Sesión iniciada: {} · esperando proceso del juego para conectar el motor…", game.title), false);
        }
    }

    /// Punto único para activar/desactivar un mod de tipo Toggle.
    /// - Con sesión y perfil verificado: escribe memoria, relee para confirmar y solo
    ///   entonces marca ON en el estado (los ticks posteriores lo reaplican).
    /// - Sin sesión, sin perfil o con fallo de escritura: el estado permanece OFF y se
    ///   muestra un aviso claro; nunca se simula un ON.
    pub fn set_mod_toggle(&mut self, game_id: &str, mod_id: &str, enabled: bool) {
        let Some(game) = self.state.find_game(game_id).cloned() else { return };
        let Some(entry) = game.mods.iter().find(|m| m.id == mod_id).cloned() else { return };
        if !matches!(entry.kind, ModKind::Toggle { .. }) { return; }
        let name = entry.name_es.clone();
        let tier = entry.tier;
        if enabled {
            if self.active_session.as_ref().map(|s| s.game_id.as_str()) != Some(game_id) {
                if let Some(g) = self.state.find_game_mut(game_id) {
                    if let Some(m) = g.mods.iter_mut().find(|m| m.id == mod_id) {
                        if let ModKind::Toggle { enabled: e } = &mut m.kind { *e = false; }
                    }
                }
                self.cue(AudioCue::Error);
                self.notify(format!("{name}: pulsa Jugar para iniciar una sesión con motor real. El mod sigue OFF."), true);
                return;
            }
            let Some(app_id) = game.steam_app_id else {
                self.notify(format!("{name}: este juego no tiene AppID/perfil verificado. El mod sigue OFF."), true);
                return;
            };
            match self.runtime.set_mod(app_id, mod_id, true) {
                Ok(summary) => {
                    if let Some(g) = self.state.find_game_mut(game_id) {
                        if let Some(m) = g.mods.iter_mut().find(|m| m.id == mod_id) {
                            if let ModKind::Toggle { enabled: e } = &mut m.kind { *e = true; }
                        }
                    }
                    self.mark_dirty();
                    self.cue(AudioCue::Enable);
                    self.notify(format!("{name}: ON · {summary}"), false);
                    if tier == 'A' && self.state.settings.auto_highlights_enabled {
                        let title = game.title.clone();
                        self.trigger_clip_event(&title, &format!("{} — {}", title, name), 'A', vec![name]);
                    }
                }
                Err(err) => {
                    if let Some(g) = self.state.find_game_mut(game_id) {
                        if let Some(m) = g.mods.iter_mut().find(|m| m.id == mod_id) {
                            if let ModKind::Toggle { enabled: e } = &mut m.kind { *e = false; }
                        }
                    }
                    self.mark_dirty();
                    self.cue(AudioCue::Error);
                    self.notify(format!("{name}: {err}"), true);
                }
            }
        } else {
            if let Some(app_id) = game.steam_app_id {
                let _ = self.runtime.set_mod(app_id, mod_id, false);
            }
            if let Some(g) = self.state.find_game_mut(game_id) {
                if let Some(m) = g.mods.iter_mut().find(|m| m.id == mod_id) {
                    if let ModKind::Toggle { enabled: e } = &mut m.kind { *e = false; }
                }
            }
            self.mark_dirty();
            self.cue(AudioCue::Disable);
            self.notify(format!("{name}: OFF"), false);
        }
    }

    /// Si hay una sesión activa sin motor conectado (juego lanzado por Steam), busca su
    /// PID y se conecta cuando aparece. Un fallo de perfil/versión bloquea reintentos.
    fn poll_runtime_attach(&mut self, ctx: &egui::Context) {
        if let Some(sess) = self.active_session.as_ref().map(|s| s.game_id.clone()) {
            if !self.runtime.is_attached() && !self.runtime_attach_blocked && Instant::now() >= self.runtime_attach_retry {
                self.runtime_attach_retry = Instant::now() + Duration::from_millis(1200);
                if self.last_scan.elapsed() >= Duration::from_secs(1) { self.refresh_processes(); }
                let Some(game) = self.state.find_game(&sess).cloned() else { return };
                if let Some(pid) = self.running_pid_for(&game.exe_name) {
                    match self.runtime.attach(pid, game.steam_app_id) {
                        Ok(msg) => { self.notify(msg, false); }
                        Err(err) => { self.runtime_attach_blocked = true; self.notify(err, true); }
                    }
                }
            }
            if self.runtime.is_attached() {
                self.runtime.tick();
                if let Some(err) = self.runtime.take_error() { self.notify(err, true); }
                ctx.request_repaint_after(Duration::from_millis(80));
            } else if self.active_session.is_some() {
                ctx.request_repaint_after(Duration::from_millis(300));
            }
        } else if self.runtime.is_attached() {
            self.runtime.detach();
        }
    }


    pub fn stop_session(&mut self) {
        let Some(sess) = self.active_session.take() else { return };
        let elapsed = sess.started_at.elapsed().as_secs();
        self.backend.detach();
        self.runtime.detach();
        self.runtime_attach_blocked = false;
        let mut mods_used = 0;
        let mut game_title = sess.game_id.clone();
        if let Some(g) = self.state.find_game_mut(&sess.game_id) {
            game_title = g.title.clone();
            mods_used = g.active_mods_count();
            g.total_play_minutes += (elapsed / 60).max(if elapsed > 10 { 1 } else { 0 });
            // Al soltar el proceso se dejan de aplicar los parches: la UI no debe seguir
            // mostrando interruptores ON sin que exista respaldo en memoria.
            for m in &mut g.mods {
                if let ModKind::Toggle { enabled } = &mut m.kind { *enabled = false; }
            }
        }
        self.state.sessions.insert(0, SessionRecord {
            game_id: sess.game_id,
            game_title: game_title.clone(),
            started_at: sess.started_label,
            duration_secs: elapsed,
            mods_used,
        });
        self.state.sessions.truncate(80);
        self.mark_dirty();
        self.cue(AudioCue::Disable);
        self.notify(format!("Sesión guardada: {game_title} ({elapsed}s)"), false);
    }

    pub fn trigger_clip_event(&mut self, game_title: &str, event_label: &str, tier: char, active_mods: Vec<String>) {
        self.state.clips.insert(0, ClipEntry {
            id: format!("c-{}", Local::now().timestamp_millis()),
            game_title: game_title.to_string(),
            event_label: event_label.to_string(),
            tier,
            duration_secs: 20,
            created_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
            active_mods,
            favorite: false,
        });
        self.state.clips.truncate(120);
        self.mark_dirty();
    }

    pub fn add_custom_game(&mut self) {
        let title = self.new_game_title.trim().to_string();
        if title.is_empty() {
            self.notify("Introduce un nombre para el juego.", true);
            return;
        }
        let exe_from_path = std::path::Path::new(self.new_game_path.trim())
            .file_name().and_then(|n| n.to_str()).map(|s| s.to_string());
        let exe_name = if !self.new_game_exe.trim().is_empty() {
            self.new_game_exe.trim().to_string()
        } else {
            exe_from_path.unwrap_or_else(|| "game.exe".to_string())
        };
        let id = format!("custom-{}", Local::now().timestamp_millis() % 10_000_000);
        let custom_exe_path = if self.new_game_path.trim().is_empty() { None } else { Some(self.new_game_path.trim().to_string()) };
        let accent = self.palette().accent;
        let g = Game {
            id: id.clone(),
            title: title.clone(),
            platform: "Custom .exe".into(),
            genre: "Local".into(),
            exe_name,
            custom_exe_path,
            steam_app_id: None,
            external_id: None,
            install_dir: None,
            size_bytes: 0,
            last_played: None,
            verified: false,
            version: "local".into(),
            creator: "Usuario".into(),
            updated_at: Local::now().format("%Y-%m-%d").to_string(),
            players_label: "Personalizado".into(),
            accent_rgb: accent,
            favorite: true,
            followed: false,
            supported: true,
            autoclip_score: 0,
            autoclip_rank: None,
            total_play_minutes: 0,
            notes_es: "Juego añadido localmente por el usuario.".into(),
            notes_en: "Locally added custom game.".into(),
            features: GameFeatures { customize: true, map: true, guide: false, clips: true, teleport: false },
            mods: starter_mods_for(&id),
            launch_args: String::new(),
            expected_build_id: None,
            compat_status: CompatStatus::CatalogOnly,
            compat_note_es: "Juego añadido manualmente: sin perfil de memoria verificado todavía.".into(),
            compat_note_en: "Manually added game: no verified memory profile yet.".into(),
            changelog: Vec::new(),
            presets: Vec::new(),
            hide_in_sidebar: false,
            game_hotkeys_disabled: false,
        };
        self.state.games.insert(0, g);
        self.new_game_title.clear();
        self.new_game_exe.clear();
        self.new_game_path.clear();
        self.show_add_game_modal = false;
        self.mark_dirty();
        self.navigate(Route::Game(id));
        self.notify(format!("Juego añadido: {title}"), false);
    }

    pub fn add_custom_mod(&mut self, game_id: &str) {
        let name = self.new_mod_name.trim().to_string();
        if name.is_empty() {
            self.notify("Escribe un nombre para el mod.", true);
            return;
        }
        let mid = format!("mod-{}", Local::now().timestamp_millis() % 10_000_000);
        let hk = if self.new_mod_hotkey.trim().is_empty() { "—".into() } else { self.new_mod_hotkey.trim().to_string() };
        let kind = if self.new_mod_is_numeric {
            ModKind::Numeric { value: 1.0, min: 0.0, max: 10.0, step: 0.5, unit: "x".into() }
        } else {
            ModKind::Toggle { enabled: false }
        };
        if let Some(g) = self.state.find_game_mut(game_id) {
            g.mods.push(ModEntry {
                id: mid,
                name_es: name.clone(),
                name_en: name.clone(),
                description_es: "Control personalizado creado por ti.".into(),
                description_en: "Custom control created by you.".into(),
                category: self.new_mod_cat,
                hotkey: hk.clone(),
                default_hotkey: hk,
                pinned: true,
                tier: 'B',
                kind,
            });
            self.new_mod_name.clear();
            self.show_add_mod_modal = false;
            self.mark_dirty();
            self.cue(AudioCue::Enable);
            self.notify(format!("Mod añadido: {name}"), false);
        }
    }

    pub fn reset_game_hotkeys(&mut self, game_id: &str) {
        let mut count = 0usize;
        if let Some(g) = self.state.find_game_mut(game_id) {
            for m in &mut g.mods {
                let target = if m.default_hotkey.is_empty() { "—".to_string() } else { m.default_hotkey.clone() };
                if m.hotkey != target {
                    m.hotkey = target;
                    count += 1;
                }
            }
        }
        self.mark_dirty();
        self.notify(format!("Atajos restablecidos a predeterminados ({count} actualizados)."), false);
    }

    pub fn clear_game_hotkeys(&mut self, game_id: &str) {
        let mut count = 0usize;
        if let Some(g) = self.state.find_game_mut(game_id) {
            for m in &mut g.mods {
                if !m.hotkey.is_empty() && m.hotkey != "—" {
                    m.hotkey = "—".to_string();
                    count += 1;
                }
            }
        }
        self.mark_dirty();
        self.notify(format!("Atajos limpiados ({count} teclas quitadas)."), false);
    }

    pub fn open_presets(&mut self, game_id: &str) {
        if self.state.find_game(game_id).is_some() {
            self.preset_name_draft.clear();
            self.show_presets_modal = true;
        }
    }

    pub fn save_mod_preset(&mut self, game_id: &str, name: &str) {
        let clean = name.trim();
        if clean.is_empty() { return; }
        let Some(g) = self.state.find_game_mut(game_id) else { return; };
        let mut enabled_mod_ids = Vec::new();
        let mut numeric_values = std::collections::BTreeMap::new();
        for m in &g.mods {
            match &m.kind {
                ModKind::Toggle { enabled: true } => enabled_mod_ids.push(m.id.clone()),
                ModKind::Numeric { value, .. } => { numeric_values.insert(m.id.clone(), *value); }
                _ => {}
            }
        }
        let preset_id = format!("preset-{}", Local::now().timestamp_millis() % 10_000_000);
        g.presets.push(ModPreset { id: preset_id, name: clean.to_string(), enabled_mod_ids, numeric_values });
        self.preset_name_draft.clear();
        self.mark_dirty();
        self.cue(AudioCue::Enable);
        self.notify(format!("Preset guardado: {clean}"), false);
    }

    pub fn apply_mod_preset(&mut self, game_id: &str, preset_id: &str) {
        let Some(preset) = self.state.find_game(game_id).and_then(|g| g.presets.iter().find(|p| p.id == preset_id)).cloned() else { return; };
        let toggle_targets: Vec<(String, bool)> = self.state.find_game(game_id)
            .map(|g| {
                g.mods.iter().filter_map(|m| {
                    if matches!(m.kind, ModKind::Toggle { .. }) {
                        Some((m.id.clone(), preset.enabled_mod_ids.contains(&m.id)))
                    } else {
                        None
                    }
                }).collect()
            })
            .unwrap_or_default();
        for (mid, want) in toggle_targets {
            self.set_mod_toggle(game_id, &mid, want);
        }
        if let Some(g) = self.state.find_game_mut(game_id) {
            for m in &mut g.mods {
                if let ModKind::Numeric { value, min, max, .. } = &mut m.kind {
                    if let Some(&v) = preset.numeric_values.get(&m.id) {
                        *value = v.clamp(*min, *max);
                    }
                }
            }
        }
        self.mark_dirty();
        self.notify(format!("Preset aplicado: {}", preset.name), false);
    }

    pub fn delete_mod_preset(&mut self, game_id: &str, preset_id: &str) {
        if let Some(g) = self.state.find_game_mut(game_id) {
            g.presets.retain(|p| p.id != preset_id);
        }
        self.mark_dirty();
        self.notify("Preset eliminado.", false);
    }

    pub fn open_launch_options(&mut self, game_id: &str) {
        if let Some(g) = self.state.find_game(game_id) {
            self.launch_args_draft = g.launch_args.clone();
            self.custom_exe_draft = g.custom_exe_path.clone().unwrap_or_default();
            self.show_launch_options_modal = true;
        }
    }

    pub fn save_launch_args(&mut self, game_id: &str, args: &str) {
        if let Some(g) = self.state.find_game_mut(game_id) {
            g.launch_args = args.trim().to_string();
        }
        self.mark_dirty();
        self.notify("Opciones de lanzamiento guardadas.", false);
    }

    pub fn set_game_custom_exe(&mut self, game_id: &str, path: &str) {
        let clean = path.trim();
        if let Some(g) = self.state.find_game_mut(game_id) {
            g.custom_exe_path = if clean.is_empty() { None } else { Some(clean.to_string()) };
        }
        self.mark_dirty();
    }

    pub fn copy_issue_report(&mut self, ctx: &egui::Context, game_id: &str) {
        let Some(g) = self.state.find_game(game_id) else { return; };
        let status = g.effective_compat_status().label(self.lang());
        let body = format!(
            "Crox {} | Juego: {} | Tienda: {} | Versión: {} | Build esperada: {} | Estado: {} | Launch args: {}",
            env!("CARGO_PKG_VERSION"),
            g.title,
            g.store_badge(),
            g.version,
            g.expected_build_id.as_deref().unwrap_or("-"),
            status,
            if g.launch_args.is_empty() { "-" } else { &g.launch_args },
        );
        ctx.copy_text(body);
        self.notify("Reporte de compatibilidad copiado al portapapeles.", false);
    }

    fn poll_remote(&mut self) {
        let cmds = match &self.remote_server {
            Some(srv) => srv.poll_commands(),
            None => return,
        };
        let mut updated = false;
        for cmd in cmds {
            match cmd {
                RemoteCommand::ToggleMod { game_id, mod_id } => {
                    let entry = self.state.find_game(&game_id).and_then(|g| g.mods.iter().find(|m| m.id == mod_id)).cloned();
                    if let Some(m) = entry {
                        match m.kind {
                            ModKind::Toggle { enabled } => {
                                // El mando remoto también pasa por la verificación de memoria.
                                self.set_mod_toggle(&game_id, &mod_id, !enabled);
                                updated = true;
                            }
                            ModKind::Action { .. } => {
                                let mut msg = None;
                                if let Some(g) = self.state.find_game_mut(&game_id) {
                                    if let Some(m) = g.mods.iter_mut().find(|m| m.id == mod_id) {
                                        if let ModKind::Action { count, last_triggered } = &mut m.kind {
                                            *count += 1;
                                            *last_triggered = Some(Local::now().format("%H:%M:%S").to_string());
                                            msg = Some(format!("[Remoto] {} (#{})", m.name_es, count));
                                        }
                                    }
                                }
                                if let Some(t) = msg {
                                    self.cue(AudioCue::Execute);
                                    self.notify(t, false);
                                    updated = true;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        if updated { self.mark_dirty(); }
        let snap = self.build_remote_snapshot();
        if let Some(ref srv) = self.remote_server {
            srv.update_snapshot(snap);
        }
    }

    fn poll_local_backend(&mut self) {
        let mut av_arrived = false;
        if let Some(ref rx) = self.av_rx {
            if let Ok(av) = rx.try_recv() {
                self.hardware_probe.av_products = av;
                self.av_rx = None;
                av_arrived = true;
            }
        }
        if av_arrived || self.last_backend_sync.elapsed() >= Duration::from_millis(1500) {
            self.last_backend_sync = Instant::now();
            self.hardware_probe = probe_hardware(self.hardware_probe.av_products.clone());
            if let Some(ref srv) = self.local_backend {
                srv.update(self.build_backend_snapshot());
            }
        }
    }

    fn build_backend_snapshot(&self) -> BackendSnapshot {
        use serde_json::json;
        let mut games_json = Vec::with_capacity(self.state.games.len());
        let mut trainers_by_id = Vec::with_capacity(self.state.games.len());
        let mut maps_json = Vec::new();
        const MAP_IDS: &[u32] = &[3764200, 2050650, 2909400, 2651280, 1196590, 2515020, 1817190, 1030840];
        for g in &self.state.games {
            let has_map = g.steam_app_id.map(|id| MAP_IDS.contains(&id)).unwrap_or(false);
            let pid = self.running_pid_for(&g.exe_name);
            games_json.push(json!({
                "id": g.id,
                "title": g.title,
                "platform": g.platform,
                "steam_app_id": g.steam_app_id,
                "mods_count": g.mods.len(),
                "active_mods": g.active_mods_count(),
                "favorite": g.favorite,
                "followed": g.followed,
                "has_map": has_map,
                "running_pid": pid,
            }));
            let mods: Vec<_> = g.mods.iter().map(|m| json!({
                "id": m.id,
                "name_es": m.name_es,
                "name_en": m.name_en,
                "hotkey": m.hotkey,
                "pinned": m.pinned,
                "tier": m.tier.to_string(),
            })).collect();
            trainers_by_id.push((g.id.clone(), json!({
                "game_id": g.id,
                "title": g.title,
                "steam_app_id": g.steam_app_id,
                "mods_count": g.mods.len(),
                "running_pid": pid,
                "mods": mods,
            })));
            if has_map {
                maps_json.push(json!({ "game_id": g.id, "title": g.title, "steam_app_id": g.steam_app_id }));
            }
        }
        let sessions_json: Vec<_> = self.state.sessions.iter().map(|s| json!({
            "game_id": s.game_id,
            "game_title": s.game_title,
            "started_at": s.started_at,
            "duration_secs": s.duration_secs,
            "mods_used": s.mods_used,
        })).collect();
        let total_session_secs: u64 = self.state.sessions.iter().map(|s| s.duration_secs).sum();
        let clips_json: Vec<_> = self.state.clips.iter().map(|c| json!({
            "id": c.id,
            "game_title": c.game_title,
            "event_label": c.event_label,
            "tier": c.tier.to_string(),
            "duration_secs": c.duration_secs,
            "created_at": c.created_at,
            "favorite": c.favorite,
        })).collect();
        let queue_json: Vec<_> = self.state.queue.iter().map(|q| json!({
            "id": q.id,
            "title": q.title,
            "platform": q.platform,
            "boosts": q.boosts,
        })).collect();
        let runtime_json = match self.runtime.info() {
            Some(info) => json!({ "attached": true, "pid": info.pid, "steam_app_id": info.steam_app_id, "title": info.title, "build": info.build_label, "verified_mods": info.verified_mods, "active_mods": info.active_mods }),
            None => json!({ "attached": false }),
        };
        BackendSnapshot {
            version: env!("CARGO_PKG_VERSION").to_string(),
            account_name: self.state.settings.account_name.clone(),
            language: format!("{:?}", self.state.settings.language),
            theme: self.state.settings.theme.palette().name.to_string(),
            pro_demo_active: self.state.pro_demo_active,
            pro_plan: self.state.pro_plan.clone(),
            boost_balance: self.state.boost_balance,
            pulse_streak_days: self.state.pulse_streak,
            pulse_voted_ids: self.state.pulse_voted_ids.clone(),
            hardware: self.hardware_probe.clone(),
            runtime_json,
            games_json,
            trainers_by_id,
            sessions_json,
            total_session_secs,
            clips_json,
            queue_json,
            maps_json,
            notifications: self.notif_history.clone(),
        }
    }

    fn handle_hotkeys(&mut self, ctx: &egui::Context) {
        if let Some((game_id, mod_id)) = self.capturing_hotkey.clone() {
            let pressed = ctx.input(|i| {
                i.events.iter().find_map(|ev| match ev {
                    egui::Event::Key { key, pressed: true, .. } => Some(*key),
                    _ => None,
                })
            });
            if let Some(key) = pressed {
                if key == egui::Key::Escape {
                    self.capturing_hotkey = None;
                    self.notify("Asignación cancelada", false);
                } else {
                    let label = format!("{key:?}");
                    if let Some(g) = self.state.find_game_mut(&game_id) {
                        if let Some(m) = g.mods.iter_mut().find(|m| m.id == mod_id) {
                            m.hotkey = label.clone();
                        }
                    }
                    self.capturing_hotkey = None;
                    self.mark_dirty();
                    self.cue(AudioCue::Enable);
                    self.notify(format!("Atajo asignado: {label}"), false);
                }
            }
            return;
        }

        if !self.state.settings.hotkeys_enabled || ctx.wants_keyboard_input() {
            // Escape cierra el overlay/menú superior aunque el foco esté en un campo de texto.
            self.close_overlays_on_escape(ctx);
            return;
        }

        self.close_overlays_on_escape(ctx);

        if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::O)) {
            self.state.settings.overlay_window_open = !self.state.settings.overlay_window_open;
            self.cue(AudioCue::Execute);
            self.mark_dirty();
        }

        if let Route::Game(ref game_id) = self.route.clone() {
            let game_hk_off = self.state.find_game(game_id).map(|g| g.game_hotkeys_disabled).unwrap_or(false);
            if game_hk_off {
                return;
            }
            let keys = [
                (egui::Key::F1, "F1"), (egui::Key::F2, "F2"), (egui::Key::F3, "F3"),
                (egui::Key::F4, "F4"), (egui::Key::F5, "F5"), (egui::Key::F6, "F6"),
                (egui::Key::F7, "F7"), (egui::Key::F8, "F8"), (egui::Key::F9, "F9"),
            ];
            for (key, name) in keys {
                if ctx.input(|i| i.key_pressed(key)) {
                    let mut target = None;
                    if let Some(m) = self.state.find_game(game_id).and_then(|g| g.mods.iter().find(|m| m.hotkey == name)).cloned() {
                        if let ModKind::Toggle { enabled } = m.kind {
                            target = Some((m.id, !enabled));
                        }
                    }
                    if let Some((mid, want)) = target {
                        // Mismo camino real que el clic en el interruptor: sin motor no hay ON.
                        self.set_mod_toggle(game_id, &mid, want);
                    }
                }
            }
        }
    }

    pub fn config_path_display(&self) -> String {
        state_path().display().to_string()
    }

    /// Cierra con Escape el overlay, menú o modal abierto de mayor prioridad.
    pub fn close_overlays_on_escape(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            return;
        }
        // El menú de ordenación de la barra lateral es el más ligero.
        if self.show_sidebar_sort_menu {
            self.show_sidebar_sort_menu = false;
            return;
        }
        // Popovers de la barra superior.
        if self.show_help_menu || self.show_remote_pro_card || self.show_notifications_popover || self.show_profile_menu {
            self.show_help_menu = false;
            self.show_remote_pro_card = false;
            self.show_notifications_popover = false;
            self.show_profile_menu = false;
            return;
        }
        if self.show_search_overlay {
            self.show_search_overlay = false;
            self.search_query.clear();
            self.search_selected = 0;
            return;
        }
        // Modales.
        if self.store_appid.is_some() {
            self.store_appid = None;
            return;
        }
        if self.show_add_mod_modal {
            self.show_add_mod_modal = false;
            return;
        }
        if self.show_add_game_modal {
            self.show_add_game_modal = false;
            return;
        }
        if self.show_remote_modal {
            self.show_remote_modal = false;
            return;
        }
        if self.show_settings_overlay {
            self.show_settings_overlay = false;
            return;
        }
        if self.show_pro_modal {
            self.show_pro_modal = false;
            return;
        }
        if self.show_lua_console {
            self.show_lua_console = false;
            return;
        }
        if self.show_diagnostics_modal {
            self.show_diagnostics_modal = false;
            return;
        }
        if self.show_presets_modal {
            self.show_presets_modal = false;
            return;
        }
        if self.show_launch_options_modal {
            self.show_launch_options_modal = false;
            return;
        }
        if self.show_changelog_modal {
            self.show_changelog_modal = false;
        }
    }
}

impl eframe::App for CroxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Splash de carga original de Crox: marca, lema y spinner. CROX_SKIP_SPLASH=1 lo omite
        // (QA) y CROX_SPLASH_MS permite alargarlo para capturas.
        let splash_ms: u64 = std::env::var("CROX_SPLASH_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(1400);
        if std::env::var("CROX_SKIP_SPLASH").is_err() && self.splash_started.elapsed().as_millis() < splash_ms as u128 {
            ui::splash::render(self, ctx);
            ctx.request_repaint_after(Duration::from_millis(16));
            return;
        }
        // Cerrar la ventana respeta el ajuste real: minimizar (sin cerrar el proceso) o salir.
        if self.state.settings.close_behavior == crox_core::model::CloseBehavior::MinimizeToTray && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        // Inicio automatico real: sincroniza HKCU Run solo cuando cambian los ajustes.
        let startup_key = (self.state.settings.auto_start, self.state.settings.start_minimized);
        if self.startup_synced != Some(startup_key) {
            match crate::startup::sync(startup_key.0, startup_key.1) {
                Ok(()) => { self.startup_synced = Some(startup_key); }
                Err(e) => { self.startup_synced = Some(startup_key); self.notify(&format!("No se pudo actualizar el inicio automático: {e}"), true); }
            }
        }
        if self.start_minimized_pending && !self.dirty {
            self.start_minimized_pending = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        // Save valid main window coordinates so next launch restores them safely.
        if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
            let (x, y) = (outer.min.x, outer.min.y);
            if x.is_finite() && y.is_finite() && x >= -40.0 && y >= -40.0 && x <= 3600.0 && y <= 2000.0 {
                let next = Some([x, y]);
                if self.state.settings.window_pos.map(|p| (p[0] - x).abs() > 8.0 || (p[1] - y).abs() > 8.0).unwrap_or(true) {
                    self.state.settings.window_pos = next;
                    self.mark_dirty();
                }
            }
        }
        if !self.state.settings.maps_enabled && (self.route == Route::Maps || self.game_tab == GameTab::Map) {
            if self.route == Route::Maps { self.route = Route::Home; }
            if self.game_tab == GameTab::Map { self.game_tab = GameTab::Customize; }
        }
        let wanted_zoom = if self.state.settings.large_text { 1.15_f32 } else { 1.0_f32 };
        if (ctx.zoom_factor() - wanted_zoom).abs() > 0.001 {
            ctx.set_zoom_factor(wanted_zoom);
        }
        if self.applied_theme != Some(self.state.settings.theme) {
            self.apply_theme(ctx, self.state.settings.theme);
        }

        if self.last_scan.elapsed() >= Duration::from_secs(4) {
            self.refresh_processes();
        }

        if self.last_library_check.elapsed() >= Duration::from_secs(6) {
            self.last_library_check = Instant::now();
            self.refresh_library_if_changed();
        }

        self.poll_remote();
        self.poll_local_backend();

        if self.dirty && self.last_save.elapsed() >= Duration::from_millis(800) {
            if save_state(&self.state).is_ok() {
                self.dirty = false;
                self.last_save = Instant::now();
            }
        }

        self.handle_hotkeys(ctx);

        // Motor real: conectar cuando aparece el proceso y reaplicar parches activos.
        self.poll_runtime_attach(ctx);

        if self.active_session.is_some() || self.remote_server.is_some() {
            ctx.request_repaint_after(Duration::from_millis(450));
        }

        if matches!(self.route, Route::Game(_)) {
            ui::game_detail::paint_background(self, ctx);
        }

        ui::topbar::render(self, ctx);
        ui::sidebar::render(self, ctx);

        let p = self.palette();
        let is_home = self.route == Route::Home;
        let is_game = matches!(self.route, Route::Game(_));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(if is_game { egui::Color32::TRANSPARENT } else { Self::c(p.canvas) })
                    .inner_margin(egui::Margin::same(if is_home || is_game { 0 } else { 20 })),
            )
            .show(ctx, |ui| {
                let mut main_scroll = egui::ScrollArea::vertical()
                    .id_salt("crox_main_scroll")
                    .scroll_bar_visibility(if is_home || is_game {
                        egui::scroll_area::ScrollBarVisibility::AlwaysHidden
                    } else {
                        egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded
                    })
                    .auto_shrink([false, false]);
                if let Some(offset) = std::env::var("CROX_QA_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()) {
                    main_scroll = main_scroll.vertical_scroll_offset(offset.max(0.0));
                }
                main_scroll.show(ui, |ui| {
                    match self.route.clone() {
                        Route::Home => ui::home::render(self, ui),
                        Route::Library => ui::library::render(self, ui),
                        Route::Queue => ui::queue::render(self, ui),
                        Route::Game(id) => ui::game_detail::render(self, ui, &id),
                        Route::Maps => ui::maps::render(self, ui),
                        Route::Clips => ui::clips::render(self, ui),
                        Route::Overlay => ui::overlay::render(self, ui),
                        Route::Processes => ui::processes::render(self, ui),
                        Route::Architecture => ui::architecture::render(self, ui),
                        Route::Settings => ui::settings::render(self, ui),
                    }
                });
            });

        if self.state.settings.focus_dot_enabled {
            ui::overlay::paint_focus_dot(self, ctx);
        }

        // Fade-through transition between routes (can be disabled in Personalización or
        // Accesibilidad → Reducir movimiento).
        if self.motion_enabled() {
            let t = (self.route_fade_started.elapsed().as_secs_f32() / 0.20).min(1.0);
            if t < 1.0 {
                let e = ui::ease_out_cubic(t);
                let fade_painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::new("crox_route_fade")));
                let a = ((1.0 - e) * 78.0) as u8;
                let full_screen = ctx.screen_rect();
                let content_rect = egui::Rect::from_min_max(egui::pos2(full_screen.left(), full_screen.top() + 59.0), full_screen.max);
                fade_painter.rect_filled(content_rect, 0.0, egui::Color32::from_black_alpha(a));
                // Fine accent sweep instead of a hard dark flash between routes.
                let y = content_rect.top() + content_rect.height() * e;
                fade_painter.rect_filled(egui::Rect::from_min_size(egui::pos2(content_rect.left(), y), egui::vec2(content_rect.width(), 2.0)), 0.0, egui::Color32::from_rgba_unmultiplied(102, 255, 170, ((1.0 - e) * 170.0) as u8));
                ctx.request_repaint();
            }
        }

        // Real separate always-on-top floating Overlay HUD window!
        if self.state.settings.overlay_window_open {
            ui::overlay::render_floating_hud(self, ctx);
        }

        ui::topbar::render_modals(self, ctx);

        let toast_motion = self.motion_enabled();
        if let Some(toast) = &self.toast {
            let now = Instant::now();
            if now < toast.expires_at {
                let p = self.palette();
                let enter = if toast_motion { ui::ease_out_cubic(now.duration_since(toast.started_at).as_secs_f32() / 0.18) } else { 1.0 };
                let exit = if toast_motion { ((toast.expires_at - now).as_secs_f32() / 0.28).clamp(0.0, 1.0) } else { 1.0 };
                let vis = enter * exit;
                if toast_motion && (enter < 1.0 || exit < 1.0) { ctx.request_repaint(); }
                let border = (if toast.is_error { Self::c(p.danger) } else { Self::c(p.accent) }).gamma_multiply(vis);
                egui::Area::new(egui::Id::new("crox_toast"))
                    .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0 + 30.0 * (1.0 - enter), -20.0 + 5.0 * (1.0 - enter)))
                    .order(egui::Order::Tooltip)
                    .show(ctx, |ui| {
                        ui.set_max_width(380.0);
                        egui::Frame::new()
                            .fill(Self::c(p.surface_alt).gamma_multiply(vis))
                            .stroke(Stroke::new(1.2_f32, border))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.set_max_width(352.0);
                                ui.add(egui::Label::new(egui::RichText::new(&toast.text).color(Self::c(p.text_primary).gamma_multiply(vis)).size(13.0)).wrap());
                            });
                    });
            } else {
                self.toast = None;
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(ref srv) = self.remote_server {
            srv.stop();
        }
        let _ = save_state(&self.state);
    }
}

#[cfg(test)]
mod library_tests {
    use super::*;
    use crox_core::catalog::default_state;
    use std::path::PathBuf;

    fn sg(app_id: u32, name: &str) -> SteamGame {
        SteamGame {
            app_id,
            name: name.into(),
            install_dir: PathBuf::from(format!("C:/Fake/Steam/{app_id}")),
            exe_name: format!("{app_id}.exe"),
            exe_path: None,
            size_bytes: 1234,
            build_id: "999".into(),
        }
    }

    fn eg(name: &str) -> EpicGame {
        EpicGame {
            app_name: name.replace(' ', ""),
            display_name: name.into(),
            install_dir: PathBuf::from(format!("C:/Fake/Epic/{name}")),
            exe_name: "Game.exe".into(),
            exe_path: None,
            size_bytes: 4321,
            version: "1.0".into(),
        }
    }

    #[test]
    fn live_library_adds_only_installed_storefront_titles_and_preserves_user_state() {
        let mut st = default_state();
        let mut custom = curated_catalog()[0].clone();
        custom.id = "custom-mine".into();
        custom.steam_app_id = None;
        st.games.push(custom);
        let steam = vec![sg(2050650, "Resident Evil 4"), sg(570, "Dota 2"), sg(999001, "Indie Instalado")];
        let epic = vec![eg("Alan Wake 2")];
        let sync = reconcile_library_state(&mut st, &steam, &epic, &[], &[]);
        assert_eq!((sync.steam, sync.epic, sync.gog, sync.xbox, sync.total, sync.added, sync.removed), (3, 1, 0, 0, 4, 4, 0));
        assert_eq!(st.games.len(), 5);
        assert!(st.games.iter().any(|g| g.title == "Dota 2" && g.steam_app_id == Some(570)));
        assert!(st.games.iter().any(|g| g.title == "Indie Instalado" && g.genre == "Steam instalado"));
        assert!(st.games.iter().any(|g| g.title == "Alan Wake 2" && g.platform == "Epic Games" && g.external_id.as_deref() == Some("epic:AlanWake2")));
        assert!(st.games.iter().any(|g| g.id == "custom-mine"));
        assert!(!st.games.iter().any(|g| g.title == "Cyberpunk 2077"));

        // User changes survive a second scan.
        let re4 = st.games.iter_mut().find(|g| g.steam_app_id == Some(2050650)).unwrap();
        re4.favorite = false;
        re4.mods[0].pinned = true;
        let sync2 = reconcile_library_state(&mut st, &steam, &epic, &[], &[]);
        assert_eq!((sync2.added, sync2.removed, sync2.total), (0, 0, 4));
        assert!(st.games.iter().find(|g| g.steam_app_id == Some(2050650)).unwrap().mods[0].pinned);

        // Uninstalling from Steam/Epic removes the game; custom .exe stays.
        let sync3 = reconcile_library_state(&mut st, &steam[..1], &[], &[], &[]);
        assert_eq!((sync3.steam, sync3.epic, sync3.removed, sync3.total), (1, 0, 3, 1));
        assert_eq!(st.games.len(), 2);
        assert!(st.games.iter().any(|g| g.id == "custom-mine"));
        assert!(st.games.iter().any(|g| g.steam_app_id == Some(2050650)));
        assert!(!st.games.iter().any(|g| g.platform == "Epic Games"));
    }

    #[test]
    fn removing_installed_game_clears_its_map_pins() {
        let mut st = default_state();
        let steam = vec![sg(2050650, "Resident Evil 4"), sg(1196590, "Resident Evil Village")];
        reconcile_library_state(&mut st, &steam, &[], &[], &[]);
        assert!(st.map_pins.iter().any(|p| p.game_id == "steam-2050650"));
        reconcile_library_state(&mut st, &steam[1..], &[], &[], &[]);
        assert!(!st.map_pins.iter().any(|p| p.game_id == "steam-2050650"));
        assert!(st.map_pins.iter().any(|p| p.game_id == "steam-1196590"));
    }

    #[test]
    fn gog_and_xbox_games_merge_cleanly_into_library() {
        let mut st = default_state();
        let gog = vec![GogGame {
            game_id: "1207658924".into(), display_name: "Witcher 3 GOG".into(),
            install_dir: PathBuf::from("C:/GOG/W3"), exe_name: "witcher3.exe".into(),
            exe_path: None, size_bytes: 0, version: "4.04".into(),
        }];
        let xbox = vec![XboxGame {
            package_id: "Sample.Pass".into(), display_name: "Sample Game Pass".into(),
            install_dir: PathBuf::from("C:/XboxGames/Sample"), exe_name: "game.exe".into(),
            exe_path: None, size_bytes: 0, version: "Game Pass".into(),
        }];
        let sync = reconcile_library_state(&mut st, &[], &[], &gog, &xbox);
        assert_eq!((sync.gog, sync.xbox, sync.total, sync.added), (1, 1, 2, 2));
        assert!(st.games.iter().any(|g| g.store_badge() == "GOG" && g.title == "Witcher 3 GOG"));
        assert!(st.games.iter().any(|g| g.store_badge() == "XBOX" && g.title == "Sample Game Pass"));
    }
}
