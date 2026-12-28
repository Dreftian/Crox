# Arquitectura de Crox 1.4.0

> Documento técnico para desarrolladores. Explica cómo está organizado el workspace, cómo fluyen los datos y dónde vive cada responsabilidad. Se actualiza con cada versión.

## 1. Vista general

Crox es una aplicación de escritorio nativa para Windows escrita **100 % en Rust** sobre `eframe`/`egui` (render inmediato por GPU, sin Electron, sin servidor web embebido). La única pieza JavaScript de todo el proyecto es la **landing promocional opcional** dentro de `web/`, escrita en **React + JSX + Vite** y compilada a archivos estáticos. El binario de escritorio no depende de `web/` para funcionar.

```
Crox/
├─ crates/                        Workspace Rust (3 crates + 1 binario)
│  ├─ crox-core/                  Dominio puro, sin UI ni sistema operativo
│  │  ├─ src/model.rs             AppState, Game, ModEntry, ModKind, AppSettings, enums
│  │  ├─ src/catalog.rs           Plantilla de catálogo + conexión con trainers reales
│  │  ├─ src/real_trainers.rs     Loader tipado del dataset real + merge idempotente
│  │  ├─ src/storage.rs           Carga/guardado JSON atómico + migraciones
│  │  ├─ src/theme.rs             13 paletas de color (Ultrabeam y variantes)
│  │  ├─ src/i18n.rs              Español / inglés de la interfaz
│  │  └─ data/trainers_real.json  Dataset real: 13 trainers, 400 controles (125 KB)
│  ├─ crox-process/               Integración con el sistema y bibliotecas de juegos
│  │  └─ src/{steam.rs, epic.rs, processes.rs, ...}
│  └─ crox-desktop/               Aplicación eframe/egui
│     ├─ src/main.rs              Ventana 1440×825 por defecto, CROX_WINDOW_SIZE / --size=AxB
│     ├─ src/app.rs               CroxApp, estado de UI, enrutado, historial, hotkeys, autosave
│     ├─ src/art.rs               Texturas embebidas (include_bytes!) y caché
│     └─ src/ui/                  Escena visual dividida por pantalla
│        ├─ mod.rs                Fuentes, layout_profile(), helpers de pintura
│        ├─ topbar.rs             Topbar + paleta de búsqueda + menú de perfil + modales
│        ├─ sidebar.rs            Navegación, lista de juegos con scroll y bloque contextual
│        ├─ home.rs               Inicio: héroes, filas, tendencias, destacados, colecciones
│        ├─ game_detail.rs        Ficha inmersiva: mods reales, pestañas, compacto 1 columna
│        ├─ settings.rs           Configuración fullscreen + modo compacto con chips
│        ├─ pro.rs                Página Crox Pro original (planes demo, banners, beneficios)
│        ├─ library.rs, maps.rs, clips.rs, queue.rs, overlay.rs, processes.rs, ui/mod.rs…
├─ assets/                        Recursos embebidos en el ejecutable
│  ├─ embedded/                   Arte de juegos, portadas, iconos, logo y arte Pro original
│  ├─ fonts/                      Inter + General Sans (OFL)
│  └─ crox.ico / crox.png         Icono de la app
├─ installer/crox.nsi             Instalador NSIS (instalación por usuario, crox://, desinstalador)
├─ build.ps1                      Build reproducible: debug, -Release, -Installer
├─ docs/                          Arquitectura, procedencia de datos, fidelidad visual y capturas
├─ tools/                         Scripts de procedencia de arte (no necesarios para compilar)
├─ web/                           Landing React + JSX + Vite (portada del repositorio)
├─ dist/                          Instalador y ZIP de la release (se publican en GitHub Releases)
└─ .github/workflows/             CI (Rust + web) y despliegue de la landing (Pages)
```

## 2. Capa de dominio — `crox-core`

`crox-core` no conoce egui ni Windows: solo tipos, reglas y E/S de archivos.

- **Estado raíz** (`AppState`): biblioteca de juegos (`games`), mods por juego, clips, sesiones, mapa de pins, cola de boosts, perfil local, ajustes (`AppSettings`), `catalog_rev`, `pro_demo_active`, `pro_plan`. Se serializa a `%APPDATA%/Crox/state.json` con escritura atómica (archivo temporal + reemplazo).
- **Juegos dinámicos**: `default_state()` ya no contiene juegos fijos. Al arrancar, `reconcile_library_state` fusiona los juegos detectados por Steam/Epic con el estado guardado; conserva mods personalizados y valores por uuid/nombre.
- **Mods** (`ModEntry`): `id`, nombres/descripciones en español e inglés, categoría, atajo, nivel (`A`/`B`), `pinned`, `kind` (`Toggle`, `Numeric{value,min,max,step,unit}`, `Action{last_triggered,count}`).
- **Trainers reales**: `real_trainers.rs` incrusta `data/trainers_real.json` con `include_str!` y lo deserializa una única vez (`OnceLock`). `merge_real_mods_into_game` sustituye las plantillas genéricas por los controles reales del juego Steam correspondiente, preservando mods `mod-*` creados por el usuario y el estado de toggles/valores/contadores cuando el nombre y el tipo coinciden. Es idempotente: si todos los uuid reales ya están presentes no vuelve a tocar nada.
- **Temas** (`theme.rs`): 13 paletas predefinidas; la activa se guarda en `AppSettings` y se aplica al inicio y al cambiarla.
- **i18n**: diccionarios español/inglés para textos de UI; el dataset real incluye textos en ambos idiomas.

### Flujo de arranque

```mermaid
flowchart LR
  A[main.rs · ventana y opciones] --> B[CroxApp::new · egui::CreationContext]
  B --> C[storage::load · state.json o default_state]
  C --> D[reconcile_library_state · Steam/Epic + merge real_trainers]
  D --> E[ArtCache::load · texturas embebidas]
  E --> F[ui::apply_theme · paleta activa]
  F --> G[update() cada frame: topbar, sidebar, vista, HUD, toast]
  G --> H[autosave atómico 800 ms tras cambios]
```

## 3. Integración de sistema — `crox-process`

- **Steam**: lee `libraryfolders.vdf` y los `appmanifest_*.acf` reales; ignora las herramientas 228980 y 431960. Obtiene AppID, nombre, carpeta y estado instalado.
- **Epic Games**: lee manifiestos `.item` en `ProgramData`/`LocalAppData` (o `EPIC_MANIFESTS_DIR`) con respaldo en `LauncherInstalled.dat`.
- **Procesos**: sondeo periódico para detectar ejecución; la sesión de juego de Crox es un registro local con inicio/duración/mods usados, no una inyección en el proceso del juego.
- Pruebas con fixtures sintéticos; no se necesita Steam/Epic reales para `cargo test`.

## 4. Aplicación de escritorio — `crox-desktop`

### 4.1 Escena y estado

`CroxApp` mantiene el `AppState`, la ruta activa (`Route`), historial atrás/adelante, `GameTab`, animaciones de héroe y transición de ruta, paleta de búsqueda (`show_search_overlay`, `search_selected`), ajustes de UI, borradores de mods, sesión activa, etc. `eframe::App::update` compone: fondo de ficha → topbar → sidebar → panel central con `ScrollArea` → HUD/floating → overlays → fade de ruta → toasts.

### 4.2 Layout responsive (`LayoutProfile`)

`ui::layout_profile(width, height)` decide el shell:

| Perfil | Condición | Sidebar | Topbar |
|---|---|---|---|
| Completo | ≥ 1320 px | 260 px, etiquetas | utilidades derechas, búsqueda 280 px |
| Intermedio | 1080–1319 px | 224 px | avatar + controles, sin cluster PRO |
| Compacto | < 1080 px | rail de iconos 76 px | búsqueda fluida; < 600 px oculta flechas y recoloca home+búsqueda |
| Mínimo de ventana | 440 × 560 | rail | grupo compacto sin solapes |

El contenido usa márgenes fluidos (`MARGIN_X` 25/21/16). `home.rs` deriva `HomeMetrics` del ancho disponible: héroes 442×248 (2 completos + parcial en escritorio; 1 grande al estrechar), tarjetas 198×94 con scroll horizontal, y las nuevas secciones (tendencias, destacados, colecciones) se reflowan a 1 columna en móvil.

### 4.3 Topbar y paleta de búsqueda (`topbar.rs`)

- Marca Crox propia (wordmark SVG rasterizado), flechas atrás/adelante, botón inicio, píldora de búsqueda, utilidades (ayuda, novedades, historial, avatar), pill PRO y controles de ventana.
- La píldora de búsqueda ya no edita texto inline: abre una **paleta** (`render_search_overlay`) con `TextEdit` `crox_search_palette_edit`, secciones «Partidas recientes» y «Mis juegos», filtrado en vivo, navegación ↑/↓/Enter/Esc y clic en fila. El identificador y el historial se limpian al navegar.
- El menú de perfil ofrece Mi perfil, Ayuda, Conectar a Steam, Discord, Recompensas, Compartir comentarios y Configuración. Importante: existe **un solo** handler con id `topbar_avatar` (un duplicado anterior cancelaba el clic).
- El pill superior muestra `ASISTENCIA DE CROX / HAZTE PRO` o `PLAN PRO / PRO ACTIVO` según `app.state.pro_demo_active`; abre la página Pro.

### 4.4 Sidebar (`sidebar.rs`)

- Fondo con gradiente vertical, borde derecho, navegación principal y bloque contextual en fichas de juego (portada, título truncado, botones, subnav Personalizar/Mapa/Mejores momentos/Sugerencias).
- La lista de juegos está dentro de un `ScrollArea` vertical con scrollbar; antes se dibujaba directa en painter y los juegos inferiores quedaban inaccesibles.
- En compacto muestra solo iconos y conserva las acciones (los iconos de navegación son clicables).
- Corrección 1.3: `max_width` de etiquetas `(w - 64).max(80)` para que el perfil intermedio de 224 px no trunque «Mejores momentos».

### 4.5 Inicio (`home.rs`)

Secciones en orden: héroes (3 tarjetas 442×248 con título, NEW/UPDATE y carrusel animado), «Mis juegos» (dinámico desde la biblioteca), «Más populares», «Nuevos y actualizados recientemente», «Explorar tendencias» (tiles 198×94), «Aspectos destacados populares» (4 tarjetas 340×176 con overlay de reproducción y pie `#Game event`) y «Colecciones de juegos» (9 accesos en cuadrícula 3×3 + barra «Todos los juegos compatibles»).

Los destacados usan capturas oficiales de Steam incrustadas (`highlight_0..3.jpg`: RDR2, Crimson Desert, Monster Hunter Wilds, ACE COMBAT 7) servidas desde `art.highlight(index)`. Las tarjetas y secciones nuevas se verificaron a 1600, 1280, 1024, 820, 640 y 480 px.

### 4.6 Ficha de juego (`game_detail.rs`)

- Fondo a pantalla completa con arte `detail_<appid>.jpg`; degradado superior para legibilidad, Topbar transparente y contenido elevado.
- Cabecera con portada 3:4 (`cover_<appid>.jpg`) 56×80, título grande, botón Jugar + dropdown (Iniciar/Detener/Abrir carpeta), estrella (contorno por defecto), campana, pill «Mods guardados» con degradado cian→violeta, Ayuda y menú.
- Panel de mods con grupos plegables por categoría real, buscador en vivo, filtro, botón `+ Mod`, toggles OFF/ON, steppers numéricos con `numeric_label` (2 decimales si `unit == "x"`, M/B para millones, número entero o decimal según step), botones de acción, atajos formateados (`Shift+F1`, `Num1`, `Ctrl+Num4`, `—`) y descripciones/instrucciones reales.
- Panel derecho: minimapa con pins (reales o zonas de demostración si el juego no tiene pins) + «Resumen de sesión» (tiempo total, mods activos, sesiones, momentos guardados, plataforma) + CTA «Elimina anuncios con Crox PRO».
- Pestañas contextuales `GameTab`: `Customize`, `Map`, `Clips`, `Tools`, `Sessions`, implementadas en `render_context_tab`; «Abrir mapa interactivo» navega a `Route::Maps` con el juego seleccionado.
- **Modo compacto** (`raw_avail < 760`): una columna con portada 48×68, título 20 px truncado, Jugar+dropdown 124×34, estrella/campana si ancho ≥ 368, pill «Guardar/Save» 112 px con PRO, toolbar en fila (Todos, búsqueda, filtro, +Mod) y panel de mods a ancho completo. Lógica de acciones duplicada en `apply_compact_actions`.
- Un `ModKind::Action` genera clips Tier A y actualiza contadores; las acciones exitosas muestran toast (respetando `notifications_enabled`).

### 4.7 Configuración (`settings.rs`)

- Escritorio: overlay **fullscreen** (#12151a) que tapa la topbar; X circular arriba a la derecha; rail de 308 px; columna de contenido con ancho máximo 710 px; footer «Buscar actualizaciones + versión».
- Compacto (`panel.width() < 980`): cabecera con versión y X; rail convertido en chips horizontales con scroll (`crox_settings_nav_scroll`); contenido bajo los chips.
- Filas adaptativas: en `< 560 px` los títulos se truncan, las descripciones usan ancho reducido y los combos/botones se recolocan a 168 px. Accesibilidad coloca los chips de Estilo/Color en fila propia y oculta descripciones secundarias de sliders.
- 7 secciones: General, Personalización, Momentos destacados, Historial de sesiones, Accesibilidad, Mi cuenta y Notificaciones.
- Controles nuevos 1.3 compatibles hacia atrás (`#[serde(default)]`): `new_overlay_enabled`, `overlay_hotkey_alt`, `voice_disabled`, `game_guide_enabled`, `auto_pin_mods`, `mod_sounds`, `highlight_pins_on_map`, `auto_highlight_events`.

### 4.8 Crox Pro (`pro.rs`)

- Pantalla fullscreen original con arte propio (`pro_hero.jpg`, `pro_overlay.jpg`, `pro_remote.jpg`, `pro_themes.jpg`), sin marca ni arte de Wand.
- Estado local: `AppState.pro_demo_active: bool` y `pro_plan: String` (vacío, `monthly`, `quarterly`, `yearly`, `trial`).
- Planes demo: Mensual 5,99 USD/mes, Trimestral 14,99 USD cada 3 meses (ahorro 16 %), Anual 39,99 USD/año (ahorro 44 %, más popular).
- Acciones (`ProAction::{Trial, Plan, Deactivate, Close}`): al activar por primera vez suma +5 a `boost_balance`; cambiar de plan no vuelve a sumar; desactivar limpia flags; Cerrar o Esc sale. Todo se persiste en `state.json` y se muestra un toast localizado.
- Layout en 3 columnas para planes y tarjetas destacadas con `ui.horizontal_top` (evita escalonado); en compacto todo apila a una columna y los textos largos usan `Label::wrap()` (la nota de demostración y el footer envolvaban mal si no).
- Hook de QA `CROX_PRO_SCROLL=<px>`: arranca la página con ese desplazamiento vertical para capturas repetibles sin depender del foco de ventana. Sin variable no tiene efecto.
- **Honestidad**: los beneficios que requerirían backend (rol de Discord, soporte prioritario) están etiquetados «· demo»; el HUD in-game local no inyecta en juegos de terceros. No existen cobros reales.

### 4.9 Animaciones y accesibilidad

- `motion_enabled()` combina `animations_enabled` y `!reduce_motion`. El héroe anima desplazamientos con `hero_anim_from/to/started` y `animate_hero_to`; la ruta hace fade de 200 ms en `ctx.layer_painter`; la paleta entra con `animate_bool_with_time`; hover y scroll suaves de tarjetas.
- Accesibilidad: contraste, punto de enfoque (estilo, tamaño 14, color, opacidad), movimiento reducido, texto grande 115 %, notificaciones y sonido. Algunas opciones dependen de integración del sistema (tema de contraste de Windows, autoarranque) y se marcan como preferencias locales.

### 4.10 Arte y empaquetado

- `art.rs` carga con `include_bytes!` + `image::load_from_memory` todas las texturas de `assets/embedded`: filas, héroes, iconos 32×32, portadas 3:4 (112×168), detalles 1280×413, highlights 680×352, logo Crox y arte Pro. No hay descargas de red en tiempo de ejecución.
- Tamaño de `assets/embedded`: 92 archivos, ~2,5 MB. `assets/fonts`: 6 TTF (Inter Regular/SemiBold/Bold/ExtraBold/Black, GeneralSans-Bold).
- `build.ps1`: compila con MinGW (`x86_64-pc-windows-gnu`, `--offline`), `-Release` y `-Installer` (NSIS + ZIP). El instalador NSIS instala por usuario en `%LOCALAPPDATA%/Crox`, registra `crox://`, accesos directos y desinstalador, y copia README, docs y las capturas de la versión.

## 5. Dataset real de trainers

`crates/crox-core/data/trainers_real.json` (125 856 B) contiene 13 juegos y 400 controles: 246 toggle, 68 slider, 65 number, 10 button, 1 selection, 10 incremental; 156 con descripción/instrucción. Cada control guarda `id` (uuid original), nombres y descripciones es/en, categoría, tipo, flags (bit 0 → Tier A), códigos de teclado y argumentos de rango (min/max/step/default) u opciones. **No guarda** `target`, `loaderArgs`, binarios ni credenciales. El detalle de procedencia y límites está en [DATA_PROVENANCE.md](DATA_PROVENANCE.md).

## 6. Landing web (`web/`)

- React 19 + JSX funcional + Vite 6, sin dependencias de UI externas. `src/App.jsx` define `Hero`, `Nav`, `Stats`, `Features`, `Mods`, `ProSection`, `Gallery`, `Architecture`, `Download`, `Footer`, `Reveal` (IntersectionObserver) y `Counter` (requestAnimationFrame).
- `src/styles.css` implementa el sistema visual: variables, glass, auroras animadas, grid, tilt 3D por CSS transform, ticker infinito, reveals, lightbox, responsive 1080/900/620 y `prefers-reduced-motion`.
- Media optimizada en `web/public/media` (capturas reales de Crox 1.4, iconos, arte Pro propio). El build `npm run build` produce `web/dist` autocontenido. Ver [web/README.md](../web/README.md).

## 7. Pruebas y calidad

- `cargo test --workspace --target x86_64-pc-windows-gnu --offline`: **18 tests** (9 core, 5 process, 4 desktop), 0 fallos.
- `cargo check`: 0 warnings tras `cargo fix` y limpieza de imports/campos muertos.
- Verificación manual con CUA: inicio y scroll, paleta con teclado, ficha real (29 mods en RE Requiem, 58 en FF VII Rebirth, 57 en RE4…), toggles/steppers/acciones, sesiones, Configuración a 1440 y 480, Pro a 1440 y 480, instalación y página web.
- CI en `.github/workflows/ci.yml` (no ejecutado aún en GitHub Actions al crear el repo): Rust tests/build en Windows y build web en Ubuntu.
