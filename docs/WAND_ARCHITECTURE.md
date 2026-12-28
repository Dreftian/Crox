# Arquitectura de Wand (WeMod 12.82.0) — Informe de Ingeniería Inversa

Informe basado exclusivamente en inspección estática de lectura sobre `C:\Users\Dreitz\AppData\Local\Wand` (sin modificar archivos de Wand ni extraer credenciales).

## 1. Resumen ejecutivo

- **Producto**: **Wand** (`12.82.0`), evolución / rebranding de **WeMod** (`WeMod LLC`).
- **Tipo de app**: Aplicación de escritorio **Electron** (`Wand.exe` = `electron.exe` renombrado) con actualizador **Squirrel.Windows** (`Update.exe`, `squirrel.exe`, `packages/Wand-12.82.0.nupkg`).
- **Migrador legado**: `WeMod.exe` en raíz (`Wand.App.Migrator` v1.0.0.0).
- **AppUserModelId**: `com.squirrel.WeMod.WeMod`.
- **Puerto local IPC/servicio**: `127.0.0.1:60801` (registrado en `%APPDATA%\Wand\service-ports.json` como `wand_desktop`).

## 2. Huella en disco y memoria medida

| Métrica | Wand 12.82.0 (Electron) | Notas |
|---|---|---|
| Carpeta total `AppData\Local\Wand` | **1,324.9 MB** | Incluye `app-12.81.0`, `app-12.82.0` y `packages/*.nupkg` |
| Versión activa `app-12.82.0` | **528.2 MB** | `Wand.exe` = 246.0 MB |
| `resources/app.asar` | **45.3 MB** | 619 JS, 3 CSS, 3 HTML, 99 WebP, 12 WOFF2, 12 SVG, audio, i18n |
| `resources/app.asar.unpacked` | **135.4 MB** | DLLs nativas, OBS/FFmpeg, trainerlib, overlay |
| RAM en reposo (bandeja, 7 procesos) | **~1,263 MB** | 6 procesos `Wand.exe` + 1 `WandAuxiliaryService.exe` (~60 MB) |
| Ventana visible al muestrear | Ninguna (`MainWindowHandle = 0`) | Ejecutándose en bandeja del sistema |

## 3. Capas y subsistemas

```
Wand.exe (Electron Main, index.js - 149 KB webpack/ncc)
 ├── BrowserWindow principal (index.html, app-*.bundle.js × 296)
 ├── BrowserWindow overlay (overlay.html, offscreen + transparent + useSharedTexture)
 ├── overlay-focus-dot.html (mira/punto de accesibilidad)
 ├── 4 addons nativos (.node):
 │    ├── static/unpacked/capture/capture_addon.node
 │    ├── static/unpacked/overlay/overlay_addon.node
 │    ├── static/unpacked/trainerlib/overlay_addon.node
 │    └── static/unpacked/native-modules/node-screenshots.win32-x64-msvc.node
 ├── WandAuxiliaryService.exe (.NET/C#, 1.18 MB) + GameLauncher.exe
 │    └── System.Management.Automation.dll + Microsoft.Management.Infrastructure.dll (WMI/PowerShell)
 ├── trainerlib/ (motor de trainers nativo)
 │    ├── TrainerHost_x64.exe / x86.exe
 │    ├── TrainerLib_x64.dll / x86.dll (+ stub/)
 │    ├── tophat_service_x64.dll / x86.dll
 │    ├── CELib_x64.dll / x86.dll
 │    ├── LuaExecutorPlugin_x64.dll
 │    ├── CodeDecompilerPlugin_x64.dll
 │    ├── ContractRuntimePlugin_x64/x86.dll
 │    ├── InputCapturePlugin_x64/x86.dll
 │    ├── OverlayPlugin_x64/x86.dll
 │    └── UnityCodeReaderPlugin_x64.dll
 └── capture/ (motor OBS + FFmpeg)
      ├── obs.dll, libobs-d3d11/opengl/winrt.dll, Qt6Core.dll
      ├── avcodec-61.dll, avformat-61.dll, ffmpeg.exe, ffprobe.exe
      ├── libx264-164.dll, obs-nvenc.dll, obs-qsv11.dll, obs-amf-test.exe
      └── win-capture (we-graphics-hook32/64.dll, inject-helper32/64.exe)
```

## 4. Stack Frontend y diseño

- **Frameworks**: Híbrido **Aurelia** (base histórica WeMod) + **React** (`react-dom-client`, `use-sync-external-store-with-selector`).
- **Estilos**: **Panda CSS** (`--made-with-panda: "🐼"`).
- **Tipografía**: La UI usa **Inter** (Regular, SemiBold, Bold, ExtraBold, Black) y **General Sans**; `Artex-Regular/Medium.woff2` y los subconjuntos de Material Symbols Rounded también están presentes. La pantalla de inicio real de 12.82.0 usa Inter en títulos, navegación y tarjetas (comprobado en `assets/fonts/` de Crox y comparando métricas de la captura).
- **Paleta real de tokens**:
  - Canvas base (`--colors-brand-ink`): `#0d0f12`
  - Superficie elevada (`--colors-brand-elevated`): `#131417`
  - Acento principal (`--colors-brand-ultrabeam`): `#e7ff0c`
  - Cian legado WeMod: `#00c7f2`
  - Acentos Pro: verde `#03f570`, azul `#41e6ef`, lavanda `#d0a8ff`, rosa `#f153ff`
  - 5 temas declarados: `default`, `green`, `orange`, `black`, `purple`.
- **Realtime / Datos / Vídeo**: Pusher JS v8.3.0, gRPC, Video.js + HLS (`@videojs/http-streaming` v3.17.2, `m3u8-parser` v7.2.0), Lottie (`confetti.json`, `fireworks.json`).
- **Telemetría / APIs**: `api.wemod.com`, `wand.com`, `api2.amplitude.com`.
- **Internacionalización**: `i18next` con **15 idiomas** (`de-DE`, `en-US`, `es-ES`, `fil-PH`, `fr-FR`, `hi-IN`, `id-ID`, `it-IT`, `ja-JP`, `ko-KR`, `pl-PL`, `pt-BR`, `th-TH`, `tr-TR`, `zh-CN`) y 216 secciones raíz.
- **Audio de feedback**: 4 packs (`Boopie`, `Melodic`, `Percussive`, `Retro`) con eventos `enable`, `disable`, `increase`, `decrease`, `execute`, `error`, `limit`.
- **Dataset local `static/data/autoclip_ranked.json`**: **2,584 juegos** clasificados (`591` recomendados para auto-highlights), con `tier_a`/`tier_b` de mods.

## 5. IPC del proceso principal (107 constantes ACTION_/EVENT_)

Agrupaciones principales detectadas en `index.js`:
- **Ventana y sistema**: `ACTION_MINIMIZE_WINDOW`, `ACTION_MAXIMIZE_WINDOW`, `ACTION_CLOSE_WINDOW`, `ACTION_SET_CLOSE_BEHAVIOR`, `ACTION_SET_AUTO_START`, `ACTION_GET_HARDWARE_PROBE`, `ACTION_GET_INSTALLED_AV_PRODUCTS`.
- **Overlay**: `ACTION_CREATE_OVERLAY_WINDOW`, `ACTION_DESTROY_OVERLAY_WINDOW`, `ACTION_OVERLAY_BLOCK_INPUT`, `ACTION_OVERLAY_UPDATE_HOTKEY`, `ACTION_UPDATE_FOCUS_DOT_SETTINGS`, `EVENT_OVERLAY_GRAPHICS_HOOKED`, `EVENT_OVERLAY_HOTKEY_PRESSED`.
- **Captura / Clips**: `ACTION_START_CAPTURE`, `ACTION_STOP_CAPTURE`, `ACTION_SAVE_CAPTURE_REPLAY_BUFFER`, `ACTION_CAPTURE_SCREENSHOT`, `EVENT_CAPTURE_ENCODER_FALLBACK`.
- **Controlador / Steam / Labs**: `ACTION_PREPARE_CONTROLLER_SESSION`, `ACTION_REQUEST_STEAM_LAUNCH`, `ACTION_WAND_LAB_CONFIGURATION`, `ACTION_RUNTIME_CLAIM/RELEASE`.
- **Actualización y presencia**: `ACTION_CHECK_FOR_UPDATE`, `ACTION_APPLY_UPDATE`, `ACTION_SET_DISCORD_PRESENCE`.

## 6. Equivalencia arquitectónica en Crox (100% Rust)

| Subsistema en Wand | Equivalente en Crox (`Rust`) |
|---|---|
| Electron Shell + React/Aurelia + Panda CSS | `crox-desktop` (`eframe` / `egui 0.31.1`, 100% nativo) |
| Estado, temas, i18n, catálogo y persistencia | `crox-core` (`serde` + `serde_json`, escritura atómica) |
| `WandAuxiliaryService` (detección/lanzamiento) | `crox-process` (`windows-sys`, `CreateToolhelp32Snapshot`, lanzamiento `.exe`) |
| `trainerlib` (abstracción de mods) | Trait `TrainerBackend` + `SafeLocalBackend` (sin inyección ni DLLs propietarias) |
| `overlay.html` + `overlay-focus-dot.html` | Vista/HUD compacto + herramienta Focus Dot (punto, mira, rejilla) |
| `autoclip_ranked.json` / My Videos | Módulo de Clips / Auto-Highlights con filtros por Tier y categoría |

> **Nota ética y legal**: Crox es una recreación arquitectónica original en Rust. No incluye assets con copyright de Wand/WeMod, no reutiliza DLLs propietarias (`CELib`, `TrainerLib`, `tophat_service`) y no realiza inyección de memoria ni evasión anti-cheat.

## 7. Rediseño visual de Crox 1.1.0

La pantalla de inicio de Crox se reconstruyó a partir de una captura real de Wand 12.82.0 (1434×823): barra superior de 56 px sin marco, sidebar de 260 px con 13 juegos e iconos reales de la caché de Steam, carrusel de héroes 442×248, filas 198×94, tipografía Inter embebida y arte oficial de Steam incrustado en el ejecutable. Las medidas, colores y diferencias conocidas están en [`VISUAL_FIDELITY.md`](VISUAL_FIDELITY.md); la captura resultante en [`capturas/crox-v1.2-home.png`](capturas/crox-v1.2-home.png).

## 8. Evolución Crox 1.2.0 — biblioteca dinámica, ficha inmersiva y Configuración

- **Biblioteca dinámica**: `crox-core::catalog::default_state()` ya no siembra juegos (`games` vacío, `catalog_rev=3`). `crox-process::steam` lee `libraryfolders.vdf`, `appmanifest_*.acf` y ejecutables; `crox-process::epic` lee manifests `.item` de Epic (ProgramData/LocalAppData, override `EPIC_MANIFESTS_DIR`, fallback `LauncherInstalled.dat`). `crox-desktop::app` reconcilia ambos orígenes (`LibrarySync`) al arrancar, cada 6 s y al pulsar «Re-escanear Steam»: añade solo títulos instalados y retira los desaparecidos, conservando `custom-*`, ajustes, favoritos y el resto de estado. Storage migra `catalog_rev < 3` eliminando juegos sembrados antiguos.
- **Ficha de juego (`ui/game_detail.rs`)**: fondo `library_hero` de 1280×413 embebido en `art.detail(app_id)`, pintado en la capa de fondo antes de los paneles con mallas de gradiente reales; `topbar` translúcida y `sidebar` en modo contextual (`SidebarAction::{Navigate,Pro,Rescan,SetTab,StartSession,StopSession}`, `GameTab::{Customize,Map,Clips,Tools,Sessions}`); 13 portadas 3:4 en `art.cover(app_id)`; motor de mods local (`SafeLocalBackend`) con búsqueda, filtro, plegado, toggles, hotkeys, stepper, aplicar, alta de mod personalizado, clips Tier A, sesiones e historial; minimapa pixel-art con pins reales/sugeridos; pestañas Mapa/Mejores momentos/Sugerencias/Sesiones.
- **Configuración (`ui/settings.rs`)**: overlay con 7 secciones (`General`, `Personalización`, `Momentos destacados`, `Historial de sesiones`, `Accesibilidad`, `Mi cuenta`, `Notificaciones`), controles segmentados, combos, paletas de temas, steppers, campos de texto, persistencia inmediata en state.json y registro `crox-diagnostico.log`. Tema, sonido, atajos y notificaciones informativas están conectados al runtime.
- **Shell (`ui/topbar.rs` y `art.rs`)**: wordmark CROX vectorial embebido, menú de perfil desplegable, píldora Pro, modal de tienda y modal Pro, toasts legibles sobre overlays. `art.rs` carga además 13 portadas, 13 fondos de detalle, iconos 84×84, héroes y logo.
- **Pruebas**: 13 tests unitarios (core, process, desktop), incluidos reconciliación con Steam/Epic sintéticos, ignorar juegos no instalados y migración de estado; más pruebas manuales release de todas las vistas nuevas.

Los límites se mantienen: no hay inyección de memoria ni evasión anti-cheat, no se incluye OBS/FFmpeg/trainerlib/CELib, los clips son registros locales y varias preferencias de sistema (auto-inicio, bandeja) son configuración persistida sin integración completa con Windows.

## 9. Evolución Crox 1.3.0 — paridad con auditoría en vivo, responsive, motion y limpieza

- **Auditoría paritaria con Wand 12.82.0**: ambas ventanas abiertas simultáneamente; se contrastaron inicio (arriba y secciones inferiores), paleta de búsqueda, menú de perfil, Configuración en sus 7 secciones, ficha de Resident Evil Requiem, foco, scroll y tamaños. Resultado y límites en [`VISUAL_FIDELITY.md`](VISUAL_FIDELITY.md) §9 y comparativas en `docs/capturas/comparativa-wand-crox-*.png`.
- **Topbar (`ui/topbar.rs`)**: `render_search_overlay` con `Area` Foreground (backdrop) + Tooltip (paleta de 630 px), apertura deslizante 0.14 s, `TextEdit` con foco automático, secciones «Partidas recientes» y «Mis juegos», navegación ↑↓/Enter/Esc/clic, cierre al navegar, limpieza de consulta. Responsive: oculta el cluster derecho cuando `full_right=false`, avatar a `x1-166`, a <600 px oculta flechas y recoloca el grupo home+buscar en `x0+100` con ancho dinámico. Se eliminó un segundo handler duplicado del avatar que impedía abrir el menú de perfil.
- **Inicio (`ui/home.rs`)**: reescrito con `HomeMetrics` (héroes 442×248 en wide, fluidos en compacto; cards 198×94 o dos columnas fluidas), carrusel animado (`hero_anim_from/to/started`, ease-out 0.26 s) y tres secciones nuevas: «Explorar tendencias» (6 tiles), «Aspectos destacados populares» (4 tarjetas 16:9 con arte 680×352 de `art.highlight(i)` y acceso a Mejores momentos) y «Colecciones de juegos» (10 accesos con iconos vectoriales y acciones reales). Tests de métricas responsive para 1600→360 px.
- **Layout (`ui/mod.rs`, `app.rs`, `main.rs`)**: `LayoutProfile {width,height,sidebar_w,margin_x,compact,full_right}` con perfiles wide ≥1320 (260), medium ≥1080 (224) y compact (rail 76); `CroxApp::layout(ctx)`, `motion_enabled()`, `animate_hero_to()`, `route_fade_started` (fundido 0.20 s). `main.rs` acepta `--size=WxH` o `CROX_WINDOW_SIZE` para QA y fija mínimo 440×560.
- **Sidebar (`ui/sidebar.rs`)**: ancho dinámico, modo rail icon-only en compacto (juego, play, iconos de pestañas, nav, icono de biblioteca y lista solo-iconos), títulos con ancho adaptativo, lista de juegos con `ScrollArea` propio (`crox_sidebar_games_scroll`, VisibleWhenNeeded), scroll de rueda funcional y sin recortes.
- **Configuración (`ui/settings.rs`)**: overlay fullscreen sin topbar; en escritorio rail 308 px, contenido máx. 710 px, X a right-34/top+52, footer; en <980 px cabecera compacta + chips horizontales desplazables y contenido completo. Filas con modo estrecho <560 px (títulos/descripciones cortas, combos 168×28, botones 168×30, Estilo/Color en fila propia, sliders sin descripción). Nuevos controles y campos en `AppSettings` con `#[serde(default)]`: `new_overlay_enabled`, `overlay_hotkey_alt`, `voice_disabled`, `game_guide_enabled`, `auto_pin_mods`, `mod_sounds`, `highlight_pins_on_map`, `auto_highlight_events`; radios de duración de clips; `session_history_enabled`; sliders de foco; toggle de contraste de Windows y notificaciones enlazado a `notify()`.
- **Ficha de juego (`ui/game_detail.rs`, `catalog.rs`)**: `render_compact` + `apply_compact_actions` para contenido <760 px (una columna, portada 48×68, toolbar y mods compactos, toggle/stepper/Aplicar/hotkey operativos); estrella en contorno por defecto (`curated_game` fuerza `favorite=false`); badges PRO con gradiente cian→violeta vía `mesh_rect`; píldora compacta «Guardar/Save»; pestañas contextuales Mapa/Clips/Sugerencias/Sesiones ya operativas.
- **Arte y limpieza**: 4 capturas oficiales de destacados en `assets/embedded/highlight_{0..3}.jpg`; se retiró `assets/covers` (fuentes crudas, 15.2 MB) y la carpeta basura de la raíz; `assets/` queda con `embedded` (88 recursos), `fonts` (6 TTF), iconos. `art.rs` añade `highlights: Vec<TextureHandle>` y `highlight(i)`.
- **Calidad**: `cargo fix` + limpieza manual de muertos/imports => 0 warnings; `cargo test --workspace --target x86_64-pc-windows-gnu --offline` => 14 tests OK (5 core + 5 process + 4 desktop); build/debug y release GNU offline; versión 1.3.0 en workspace, `build.ps1` y NSI.
- **Límites**: siguen vigentes los de 1.2 y los descritos en README y VISUAL_FIDELITY §9 (sin backend remoto de mods, sin inyección, sin anuncios, feed de inicio local, Epic solo con tests sintéticos).


---

## 10. Crox 1.4.0 — evolución de arquitectura y datos

### 10.1 Crate `crox-core`: trainers reales

- Nuevo `crates/crox-core/src/real_trainers.rs` (`pub mod real_trainers` en `lib.rs`) con `include_str!("../data/trainers_real.json")` cargado una vez con `OnceLock`. Expone `real_dataset()`, `real_mods_for_steam_app(app_id)`, `real_stats()` y `merge_real_mods_into_game(&mut Game, app_id)`.
- Mapeo: `toggle → ModKind::Toggle{enabled:false}`; `slider|number → ModKind::Numeric{value:min si el rango incluye 0, si no min, min, max, step, unit}`; `button|incremental|selection → ModKind::Action{count, last_triggered}`; `selection` añade la lista de opciones a la descripción; `incremental` añade incrementos disponibles. Tier A = `flags & 1`. Hotkeys formateados con modificadores (Shift/Ctrl/Alt), Num0–9, F1–F12, letras o «—».
- Emparejamiento por `name_en` + tipo para conservar enabled/valor/contador/pin de estados previos; los mods personalizados `mod-*` se mantienen. Idempotencia: si todos los ids reales ya existen, no se duplica nada aunque haya mods extra.
- `catalog.rs::starter_mods_for` devuelve los mods reales para `steam-<appid>` con trainer y las 5 plantillas genéricas en caso contrario. `app.rs::reconcile_library_state` llama al merge para juegos Steam ya existentes, migrando automáticamente estados 1.3.
- Dataset: 13 juegos, 400 controles, 125.856 bytes; procedencia y límites en `docs/DATA_PROVENANCE.md`.

### 10.2 Estado, UI y Pro

- `AppState` (model.rs) añade `pro_demo_active: bool` y `pro_plan: String` con `#[serde(default)]`; `default_state` los inicializa inactivos. Los tests existentes siguen válidos.
- Nuevo módulo `crates/crox-desktop/src/ui/pro.rs` (~25 KB): pantalla fullscreen en `Order::Foreground`, hero con `pro_hero.jpg`, tarjetas de planes (`PLANS`), banners (`pro_overlay/remote/themes.jpg`), beneficios y footer. `ProAction::{Trial, Plan(String), Deactivate, Close}` se aplica tras la UI; activar suma +5 a `boost_balance` solo si el estado estaba inactivo y marca `dirty` para guardar.
- `art.rs` carga `pro_hero`, `pro_overlay`, `pro_remote`, `pro_themes` desde `assets/embedded` con claves `crox-pro-*`; `ui/mod.rs` declara `pub mod pro`. `ui/topbar.rs::render_modals` delega en `crate::ui::pro::render(app, ctx)`; la píldora superior muestra HAZTE PRO o PRO ACTIVO/PLAN PRO según estado.
- Ficha: `game_detail.rs` mantiene vista ancha y vista compacta (<760 px de espacio útil); `numeric_label` formatea valores según paso/unidad (x con 2 decimales, M/B para millones, decimales según step). Hook opcional de QA `CROX_PRO_SCROLL=<px>` para capturas de la página Pro; `CROX_WINDOW_SIZE`/--size sigue disponible.

### 10.3 Web JSX y repositorio

- `web/`: React 19 + Vite 6 + plugin-react; `src/App.jsx` (~380 líneas) con Hero/Nav/Stats/Features/Mods/ProSection/Gallery/Architecture/Download/Footer; `src/styles.css` con sistema visual oscuro, animaciones y responsive; `public/media` con capturas reales optimizadas e icons; fuentes Inter empaquetadas en `src/fonts`.
- `web/dist` se genera con `npm run build`; el binario Rust no depende de la web.
- Repositorio profesional: LICENSE MIT, README 1.4, docs/ARCHITECTURE.md, docs/DATA_PROVENANCE.md, docs/comparativas, assets/README, tools/README, .gitignore y workflows `.github/workflows/ci.yml` + `pages.yml`.
- Build release 1.4.0: binario 10.550.784 B; 18 tests (9 core, 5 process, 4 desktop); 0 warnings; instalador NSIS con 15 capturas 1.4 y 4 documentos.
