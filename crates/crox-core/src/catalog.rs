use crate::model::{
    AppSettings, AppState, ChangelogEntry, ClipEntry, CompatStatus, Game, GameFeatures, MapPin,
    ModCategory, ModEntry, ModKind, QueueItem,
};

pub const CURATED_STEAM_IDS: [u32; 13] = [
    2050650, 3764200, 2531310, 3378960, 287290, 2373990, 2246340, 2515020, 2651280, 1196590,
    2909400, 1030840, 1817190,
];

pub fn is_curated_steam_app(app_id: u32) -> bool {
    CURATED_STEAM_IDS.contains(&app_id)
}

fn toggle(id: &str, es: &str, en: &str, des: &str, den: &str, cat: ModCategory, hk: &str, tier: char) -> ModEntry {
    ModEntry {
        id: id.into(),
        name_es: es.into(),
        name_en: en.into(),
        description_es: des.into(),
        description_en: den.into(),
        category: cat,
        hotkey: hk.into(),
        default_hotkey: hk.into(),
        pinned: false,
        tier,
        kind: ModKind::Toggle { enabled: false },
    }
}

fn numeric(id: &str, es: &str, en: &str, des: &str, den: &str, cat: ModCategory, hk: &str, value: f32, min: f32, max: f32, step: f32, unit: &str) -> ModEntry {
    ModEntry {
        id: id.into(),
        name_es: es.into(),
        name_en: en.into(),
        description_es: des.into(),
        description_en: den.into(),
        category: cat,
        hotkey: hk.into(),
        default_hotkey: hk.into(),
        pinned: false,
        tier: 'B',
        kind: ModKind::Numeric { value, min, max, step, unit: unit.into() },
    }
}

fn action(id: &str, es: &str, en: &str, des: &str, den: &str, cat: ModCategory, hk: &str, tier: char) -> ModEntry {
    ModEntry {
        id: id.into(),
        name_es: es.into(),
        name_en: en.into(),
        description_es: des.into(),
        description_en: den.into(),
        category: cat,
        hotkey: hk.into(),
        default_hotkey: hk.into(),
        pinned: false,
        tier,
        kind: ModKind::Action { last_triggered: None, count: 0 },
    }
}

/// Creates starter modular profiles for a newly discovered Steam game.
pub fn starter_mods_for(game_id: &str) -> Vec<ModEntry> {
    // Curated Steam titles expose the real trainer metadata recovered from Wand 12.82.0.
    if let Some(app_id) = game_id.strip_prefix("steam-").and_then(|s| s.parse::<u32>().ok()) {
        if let Some(real) = crate::real_trainers::real_mods_for_steam_app(app_id) {
            return real;
        }
        // Steam titles without recovered trainer data (Dota 2, Aniimo, utilities…) cannot be
        // modded by Crox; Wand groups them under "Iniciar sin mods" instead of faking toggles.
        return Vec::new();
    }
    vec![
        toggle(&format!("{game_id}-hp"), "Salud ilimitada", "Unlimited Health", "Interruptor local / perfil (sin inyección).", "Local profile toggle (no memory injection).", ModCategory::Player, "F1", 'A'),
        toggle(&format!("{game_id}-ammo"), "Munición / energía infinita", "Unlimited Ammo / Energy", "Perfil listo para conectar a adaptadores legítimos.", "Profile ready for legitimate mod adapters.", ModCategory::Weapons, "F2", 'B'),
        toggle(&format!("{game_id}-stam"), "Resistencia ilimitada", "Unlimited Stamina", "Control rápido con atajo configurable.", "Quick toggle with rebindable hotkey.", ModCategory::Stats, "F3", 'B'),
        numeric(&format!("{game_id}-speed"), "Multiplicador de velocidad", "Speed Multiplier", "Ajusta el valor objetivo del perfil.", "Adjusts target profile multiplier.", ModCategory::Physics, "F4", 1.0, 0.5, 4.0, 0.25, "x"),
        action(&format!("{game_id}-snap"), "Marcar highlight manual", "Log Manual Highlight", "Registra un marcador de momento destacado.", "Logs a highlight marker into Clips.", ModCategory::Game, "F5", 'A'),
    ]
}

fn curated_game(
    app_id: u32,
    title: &str,
    exe_name: &str,
    genre: &str,
    accent_rgb: [u8; 3],
    _favorite: bool,
    autoclip_score: u32,
    autoclip_rank: Option<u32>,
    note_es: &str,
    note_en: &str,
) -> Game {
    let id = format!("steam-{app_id}");
    Game {
        id: id.clone(),
        title: title.into(),
        platform: "Steam".into(),
        genre: genre.into(),
        exe_name: exe_name.into(),
        custom_exe_path: None,
        steam_app_id: Some(app_id),
        external_id: None,
        install_dir: None,
        size_bytes: 0,
        last_played: None,
        verified: true,
        version: "Steam".into(),
        creator: "Crox Catalog".into(),
        updated_at: "2026-12-28".into(),
        players_label: format!("AppID {app_id}"),
        accent_rgb,
        favorite: false,
        followed: false,
        supported: true,
        autoclip_score,
        autoclip_rank,
        total_play_minutes: 0,
        notes_es: note_es.into(),
        notes_en: note_en.into(),
        features: GameFeatures { customize: true, map: true, guide: true, clips: true, teleport: false },
        mods: starter_mods_for(&id),
        launch_args: String::new(),
        expected_build_id: None,
        compat_status: if app_id == 287290 { CompatStatus::Verified } else { CompatStatus::CatalogOnly },
        compat_note_es: if app_id == 287290 {
            "RE2 v5.00 x86 (TimeDateStamp 0x5C9057AC): 7/8 controles activos (4 escritura + 3 hooks). Mega XP bloqueado.".into()
        } else {
            "Catálogo local sin perfil de memoria verificado todavía. Juegos x64 pendientes.".into()
        },
        compat_note_en: if app_id == 287290 {
            "RE2 v5.00 x86 (TimeDateStamp 0x5C9057AC): 7/8 active controls (4 memory + 3 hooks). Mega XP blocked.".into()
        } else {
            "Local catalog entry without a verified memory profile yet. x64 titles pending.".into()
        },
        changelog: default_changelog_for(app_id),
        presets: Vec::new(),
        hide_in_sidebar: false,
        game_hotkeys_disabled: false,
    }
}

pub fn default_changelog_for(app_id: u32) -> Vec<ChangelogEntry> {
    if app_id == 287290 {
        vec![
            ChangelogEntry {
                version: "1.17.0".into(),
                date: "2027-01-01".into(),
                summary_es: "Añadidos presets por juego, opciones de lanzamiento, reset/limpieza de atajos y semáforo de compatibilidad.".into(),
                summary_en: "Added per-game presets, launch options, hotkey reset/clear, and compatibility badge.".into(),
            },
            ChangelogEntry {
                version: "1.11.1".into(),
                date: "2026-12-31".into(),
                summary_es: "Corregido rollback de parches E9 huérfanos en hooks x86 (Matar Rápido / Sin Recargar / Objetos).".into(),
                summary_en: "Fixed rollback of stale E9 patches on x86 hooks (Fast Kill / No Reload / Items).".into(),
            },
            ChangelogEntry {
                version: "1.10.1".into(),
                date: "2026-12-31".into(),
                summary_es: "No Reload restaurado a RVA 0x313585 (ruta real de disparo); SP como escritura directa.".into(),
                summary_en: "No Reload restored to RVA 0x313585 (actual fire path); SP as direct write.".into(),
            },
        ]
    } else {
        Vec::new()
    }
}

/// Rich metadata templates for the 13 titles featured in the Wand reference capture.
/// These are NOT seeded into the library: a template is only materialised when the title is
/// actually installed in the user's Steam library.
pub fn curated_catalog() -> Vec<Game> {
    vec![
        curated_game(2050650, "Resident Evil 4", "re4.exe", "Survival Horror", [232, 86, 72], true, 44, Some(1),
            "Remake de terror y acción. Perfil de adaptador local para pruebas sin inyección.",
            "Horror-action remake. Local adapter profile for safe, non-injecting use."),
        curated_game(3764200, "Resident Evil Requiem", "re9.exe", "Survival Horror", [214, 226, 244], true, 41, Some(2),
            "Nueva entrega de la saga Resident Evil. Perfil preparado para conectar cuando el juego esté en marcha.",
            "New chapter in the Resident Evil saga. Profile ready to attach when the game is running."),
        curated_game(2531310, "The Last of Us Part II Remastered", "tlou-ii.exe", "Acción / Aventura", [255, 143, 163], false, 36, Some(3),
            "Edición remasterizada para PC. Incluye marcadores de momentos y guía de progreso.",
            "PC remastered edition. Includes highlight markers and a progress guide."),
        curated_game(3378960, "Lost Soul Aside", "LostSoulAside.exe", "Acción / RPG", [56, 182, 255], false, 31, None,
            "Acción estilizada. Perfil de controles y clips automáticos configurables.",
            "Stylized action RPG. Controls profile and configurable auto clips."),
        curated_game(287290, "Resident Evil Revelations 2", "rerev2.exe", "Survival Horror", [190, 79, 255], false, 28, None,
            "Aventura episódica de Resident Evil. Perfil de sesión y atajos rápidos.",
            "Episodic Resident Evil adventure. Session profile and quick hotkeys."),
        curated_game(2373990, "Solo Leveling: ARISE OVERDRIVE", "SoloLeveling.exe", "Acción / RPG", [111, 143, 255], false, 30, None,
            "Acción basada en Solo Leveling. Perfil de herramientas y registro de sesiones.",
            "Solo Leveling action RPG. Tools profile and session logging."),
        curated_game(2246340, "Monster Hunter Wilds", "MonsterHunterWilds.exe", "Acción / Caza", [255, 192, 77], true, 38, Some(4),
            "Caza de monstruos en mundo abierto. Perfil de adaptador local y estadísticas.",
            "Open-world monster hunting. Local adapter profile and statistics."),
        curated_game(2515020, "FINAL FANTASY XVI", "ffxvi.exe", "Acción / RPG", [229, 94, 94], false, 33, None,
            "RPG de acción de la saga Final Fantasy. Perfil de controles y clips.",
            "Action RPG in the Final Fantasy saga. Controls profile and clips."),
        curated_game(2651280, "Marvel's Spider-Man 2", "Spider-Man2.exe", "Acción / Aventura", [230, 62, 62], true, 40, Some(5),
            "Aventura de superhéroes en Nueva York. Perfil local para sesiones y capturas.",
            "Superhero adventure across New York. Local profile for sessions and captures."),
        curated_game(1196590, "Resident Evil Village", "re8.exe", "Survival Horror", [236, 225, 196], true, 37, None,
            "Terror en primera persona. Incluye mapa de puntos clave y guía local.",
            "First-person horror. Includes key map pins and a local guide."),
        curated_game(2909400, "FINAL FANTASY VII REBIRTH", "ff7rebirth.exe", "Acción / RPG", [120, 196, 255], false, 32, None,
            "Segunda parte del remake de Final Fantasy VII. Perfil de herramientas y progreso.",
            "Second part of the Final Fantasy VII remake. Tools profile and progress tracking."),
        curated_game(1030840, "Mafia: Definitive Edition", "MafiaDefinitiveEdition.exe", "Acción / Mundo abierto", [255, 120, 60], false, 27, None,
            "Remake de Mafia con narrativa cinematográfica. Perfil de sesión y atajos.",
            "Cinematic Mafia remake. Session profile and hotkeys."),
        curated_game(1817190, "Marvel's Spider-Man: Miles Morales", "MilesMorales.exe", "Acción / Aventura", [255, 102, 196], false, 29, None,
            "Aventura de Miles Morales. Perfil de capturas y registro de sesiones.",
            "Miles Morales adventure. Captures profile and session history."),
    ]
}

/// Builds a live library entry from a real Steam manifest. Curated games keep their rich
/// profile, while any other installed Steam title gets a generic, fully usable profile.
pub fn steam_game_from_scan(
    curated: &[Game],
    app_id: u32,
    name: &str,
    install_dir: &str,
    exe_name: &str,
    exe_path: Option<&str>,
    size_bytes: u64,
    build_id: &str,
    fallback_accent: [u8; 3],
) -> Game {
    let id = format!("steam-{app_id}");
    let resolved_exe = if exe_name.is_empty() { "game.exe".to_string() } else { exe_name.to_string() };
    if let Some(mut g) = curated.iter().find(|g| g.steam_app_id == Some(app_id)).cloned() {
        g.install_dir = Some(install_dir.to_string());
        g.size_bytes = size_bytes;
        g.exe_name = resolved_exe;
        g.custom_exe_path = exe_path.map(str::to_string);
        g.verified = exe_path.map(|p| std::path::Path::new(p).is_file()).unwrap_or(true);
        if !build_id.is_empty() {
            g.version = format!("build {build_id}");
        }
        return g;
    }
    generic_game(
        id,
        name,
        "Steam",
        "Steam instalado",
        &resolved_exe,
        exe_path,
        Some(install_dir),
        size_bytes,
        if build_id.is_empty() { "Steam".into() } else { format!("build {build_id}") },
        fallback_accent,
        format!("Steam AppID {app_id}"),
        Some(app_id),
        None,
    )
}

/// Builds a live library entry from an installed Epic Games Launcher manifest.
pub fn epic_game_from_scan(
    app_name: &str,
    display_name: &str,
    install_dir: &str,
    exe_name: &str,
    exe_path: Option<&str>,
    size_bytes: u64,
    version: &str,
    accent: [u8; 3],
) -> Game {
    let slug: String = app_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    generic_game(
        format!("epic-{slug}"),
        display_name,
        "Epic Games",
        "Epic Games instalado",
        exe_name,
        exe_path,
        Some(install_dir),
        size_bytes,
        version.to_string(),
        accent,
        format!("Epic · {app_name}"),
        None,
        Some(format!("epic:{app_name}")),
    )
}

/// Builds a live library entry from an installed GOG Galaxy registry entry.
#[allow(clippy::too_many_arguments)]
pub fn gog_game_from_scan(
    game_id: &str,
    display_name: &str,
    install_dir: &str,
    exe_name: &str,
    exe_path: Option<&str>,
    size_bytes: u64,
    version: &str,
    accent: [u8; 3],
) -> Game {
    let slug: String = game_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    generic_game(
        format!("gog-{slug}"),
        display_name,
        "GOG Galaxy",
        "GOG instalado",
        exe_name,
        exe_path,
        Some(install_dir),
        size_bytes,
        version.to_string(),
        accent,
        format!("GOG · {game_id}"),
        None,
        Some(format!("gog:{game_id}")),
    )
}

/// Builds a live library entry from an installed Xbox / PC Game Pass title.
#[allow(clippy::too_many_arguments)]
pub fn xbox_game_from_scan(
    package_id: &str,
    display_name: &str,
    install_dir: &str,
    exe_name: &str,
    exe_path: Option<&str>,
    size_bytes: u64,
    version: &str,
    accent: [u8; 3],
) -> Game {
    let slug: String = package_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    generic_game(
        format!("xbox-{slug}"),
        display_name,
        "Xbox / Game Pass",
        "PC Game Pass instalado",
        exe_name,
        exe_path,
        Some(install_dir),
        size_bytes,
        version.to_string(),
        accent,
        format!("Xbox · {package_id}"),
        None,
        Some(format!("xbox:{package_id}")),
    )
}

#[allow(clippy::too_many_arguments)]
fn generic_game(
    id: String,
    title: &str,
    platform: &str,
    genre: &str,
    exe_name: &str,
    exe_path: Option<&str>,
    install_dir: Option<&str>,
    size_bytes: u64,
    version: String,
    accent_rgb: [u8; 3],
    store_label: String,
    steam_app_id: Option<u32>,
    external_id: Option<String>,
) -> Game {
    Game {
        external_id,
        id: id.clone(),
        title: title.to_string(),
        platform: platform.to_string(),
        genre: genre.to_string(),
        exe_name: exe_name.to_string(),
        custom_exe_path: exe_path.map(str::to_string),
        steam_app_id,
        install_dir: install_dir.map(str::to_string),
        size_bytes,
        last_played: None,
        verified: exe_path.map(|p| std::path::Path::new(p).is_file()).unwrap_or(true),
        version,
        creator: "Detectado en tu PC".into(),
        updated_at: "Instalado".into(),
        players_label: store_label,
        accent_rgb,
        favorite: false,
        followed: false,
        supported: true,
        autoclip_score: 20,
        autoclip_rank: None,
        total_play_minutes: 0,
        notes_es: format!("Juego instalado detectado automáticamente en {platform}."),
        notes_en: format!("Installed game auto-detected in {platform}."),
        features: GameFeatures { customize: true, map: true, guide: true, clips: true, teleport: false },
        mods: starter_mods_for(&id),
        launch_args: String::new(),
        expected_build_id: None,
        compat_status: if matches!(steam_app_id, Some(570) | Some(4126040)) {
            CompatStatus::AntiCheatBlocked
        } else if steam_app_id == Some(287290) {
            CompatStatus::Verified
        } else {
            CompatStatus::CatalogOnly
        },
        compat_note_es: if matches!(steam_app_id, Some(570) | Some(4126040)) {
            "Título multijugador/protegido: Crox solo permite lanzarlo sin mods.".into()
        } else {
            String::new()
        },
        compat_note_en: if matches!(steam_app_id, Some(570) | Some(4126040)) {
            "Multiplayer/protected title: Crox only allows launching it without mods.".into()
        } else {
            String::new()
        },
        changelog: steam_app_id.map(default_changelog_for).unwrap_or_default(),
        presets: Vec::new(),
        hide_in_sidebar: false,
        game_hotkeys_disabled: false,
    }
}

/// Default state no longer fakes installed games. The live library is populated from real
/// Steam/Epic manifests by CroxApp::sync_library, so uninstalling a game removes it on the
/// next scan and installing a game adds it automatically.
pub fn default_state() -> AppState {
    let games: Vec<Game> = Vec::new();
    let queue = vec![
        QueueItem { id: "q-guildrun".into(), title: "Guildrun".into(), platform: "Steam".into(), kind_es: "Próximamente".into(), kind_en: "Upcoming".into(), position: 1, boosts: 87439, creator: "Comunidad".into() },
        QueueItem { id: "q-kh25".into(), title: "KINGDOM HEARTS HD 2.5 RE MIX".into(), platform: "Steam".into(), kind_es: "Próximamente".into(), kind_en: "Upcoming".into(), position: 2, boosts: 64926, creator: "Comunidad".into() },
        QueueItem { id: "q-bioshock-infinite".into(), title: "BioShock Infinite: Clash in the Clouds".into(), platform: "Steam".into(), kind_es: "En votación".into(), kind_en: "Voting".into(), position: 3, boosts: 50943, creator: "Comunidad".into() },
        QueueItem { id: "q-bioshock2".into(), title: "BioShock 2: Minerva's Den".into(), platform: "Steam".into(), kind_es: "Game Pass".into(), kind_en: "Game Pass".into(), position: 4, boosts: 42382, creator: "Comunidad".into() },
        QueueItem { id: "q-dropnauts".into(), title: "Dropnauts".into(), platform: "Steam".into(), kind_es: "En votación".into(), kind_en: "Voting".into(), position: 5, boosts: 35275, creator: "Comunidad".into() },
        QueueItem { id: "q-nightreign".into(), title: "ELDEN RING NIGHTREIGN".into(), platform: "Steam".into(), kind_es: "Próximamente".into(), kind_en: "Upcoming".into(), position: 6, boosts: 31840, creator: "Comunidad".into() },
    ];

    let map_pins = vec![
        MapPin { id: "p-1".into(), game_id: "steam-2050650".into(), label: "Casa del lago".into(), category: "Punto clave".into(), x: 0.34, y: 0.38, notes: "Zona inicial de la aldea y primer punto de guardado.".into() },
        MapPin { id: "p-2".into(), game_id: "steam-2050650".into(), label: "Castillo Salazar".into(), category: "Misión".into(), x: 0.56, y: 0.52, notes: "Capítulo del castillo — ruta principal.".into() },
        MapPin { id: "p-3".into(), game_id: "steam-2050650".into(), label: "Almacén del lago".into(), category: "Botín".into(), x: 0.68, y: 0.72, notes: "Recursos y munición antes del siguiente capítulo.".into() },
        MapPin { id: "p-4".into(), game_id: "steam-1196590".into(), label: "Aldea principal".into(), category: "Punto clave".into(), x: 0.38, y: 0.46, notes: "Plaza central y campamento del Duque.".into() },
        MapPin { id: "p-5".into(), game_id: "steam-1196590".into(), label: "Castillo Dimitrescu".into(), category: "Misión".into(), x: 0.60, y: 0.54, notes: "Ala principal del castillo y salas de las hijas.".into() },
    ];

    let clips = vec![
        ClipEntry { id: "c-1".into(), game_title: "Resident Evil 4".into(), event_label: "Descubrimiento — ruta completada".into(), tier: 'A', duration_secs: 24, created_at: "2026-12-26 21:14".into(), active_mods: vec!["Salud ilimitada".into(), "Munición infinita".into()], favorite: true },
        ClipEntry { id: "c-2".into(), game_title: "Monster Hunter Wilds".into(), event_label: "Cacería — sin recibir daño".into(), tier: 'B', duration_secs: 38, created_at: "2026-12-25 19:42".into(), active_mods: vec!["Resistencia ilimitada".into()], favorite: false },
    ];

    AppState {
        catalog_rev: 3,
        settings: AppSettings::default(),
        boost_balance: 5,
        games,
        queue,
        map_pins,
        clips,
        sessions: Vec::new(),
        pro_demo_active: false,
        pro_plan: String::new(),
        pulse_votes: 0,
        pulse_last_daily: String::new(),
        pulse_streak: 0,
        pulse_voted_ids: Vec::new(),
        map_found: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::starter_mods_for;

    #[test]
    fn steam_titles_without_trainer_never_get_placeholder_mods() {
        // Dota 2 (570) and Aniimo (4126040) are installed on the test machine but are not
        // moddable like Wand: they belong to "Iniciar sin mods", with zero controls.
        assert!(starter_mods_for("steam-570").is_empty());
        assert!(starter_mods_for("steam-4126040").is_empty());
        assert!(starter_mods_for("steam-999999999").is_empty());
    }

    #[test]
    fn real_steam_titles_keep_their_wand_dataset() {
        assert_eq!(starter_mods_for("steam-287290").len(), 8); // RE Revelations 2
        assert_eq!(starter_mods_for("steam-3764200").len(), 29); // RE Requiem
        assert_eq!(starter_mods_for("steam-1030840").len(), 7); // Mafia DE
    }

    #[test]
    fn custom_non_steam_profiles_keep_local_controls() {
        assert!(!starter_mods_for("custom-demo").is_empty());
    }
}
