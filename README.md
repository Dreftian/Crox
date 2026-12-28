# Crox

**Tus juegos. Tus mods. Sin límites.**  
Aplicación de escritorio nativa para Windows escrita en **Rust** (egui/eframe), con una landing web en **React + JSX** y una página **Crox Pro** original. Inspirada en la experiencia de usuario de Wand 12.82.0, sin Electron ni dependencias de su backend.

[![Release](https://img.shields.io/badge/release-v1.4.0-39d8d9)](https://github.com/Dreftian/Crox/releases/tag/v1.4.0)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B%20%7C%20Windows%20x64-ea5b1c)](https://github.com/Dreftian/Crox)
[![Tests](https://img.shields.io/badge/tests-18%20passing-34d399)](https://github.com/Dreftian/Crox/actions)
[![License](https://img.shields.io/badge/license-MIT-7c5cff)](LICENSE)

- **Repositorio:** https://github.com/Dreftian/Crox
- **Landing (GitHub Pages):** https://dreftian.github.io/Crox/
- **Descargar instalador:** [Crox-Setup-1.4.0.exe](https://github.com/Dreftian/Crox/releases/download/v1.4.0/Crox-Setup-1.4.0.exe) (~15,3 MB; tamaños y SHA-256 exactos en la página de la release)
- **ZIP portable:** [Crox-1.4.0-portable-win64.zip](https://github.com/Dreftian/Crox/releases/download/v1.4.0/Crox-1.4.0-portable-win64.zip) (~16,4 MB)

> **Honestidad primero.** Crox 1.4 integra los **400 controles reales de 13 trainers** (nombres, categorías, tipos, rangos, atajos, descripciones en español e inglés) extraídos de la caché local de Wand 12.82.0. Son **metadatos y controles locales persistentes**: Crox no descarga binarios, no inyecta memoria en juegos y no ejecuta los trucos dentro del juego. La ejecución real corresponde a Wand/WeMod con la cuenta del usuario. Crox Pro es una **demostración local sin cobros ni suscripciones reales**.

---

## Novedades de Crox 1.4.0

| Área | Qué incluye |
|---|---|
| **400 mods reales** | 13 juegos con trainer; RE Requiem pasa de 5 plantillas a **29 controles reales**, Lost Soul Aside a 39, FF VII Rebirth a 58, Monster Hunter Wilds a 59 y RE4 a 57. Se conservan los 13 juegos del catálogo y las 5 plantillas solo para juegos sin trainer. |
| **Motor de datos** | `crates/crox-core/data/trainers_real.json` + `real_trainers.rs` con tipos normalizados (toggle, slider, number, button, selection, incremental), atajos como `Num1`, `Shift+F1`, `Ctrl+Num4`, rangos, valores por defecto y opciones. Merge idempotente que preserva mods personalizados y ajustes previos. |
| **Página Crox Pro original** | Pantalla completa con arte cósmico propio, 3 planes demo (Mensual 5,99 USD, Trimestral 14,99 USD, Anual 39,99 USD), 3 banners de funciones, 6 beneficios demonstrables y estado persistente `pro_demo_active` / `pro_plan`. La píldora superior cambia a **PRO ACTIVO** y se suman **+5 Boosts** la primera vez que se activa un plan. |
| **Simulador realista de controles** | Sliders y contadores muestran valores con formato adaptado (unidades, millones, decimales según paso); sección compacta a 480 px con las mismas acciones reales. |
| **Responsive 440 px – 4K** | Tres perfiles de shell (rail de iconos 76 px, barra intermedia 224 px, barra completa 260 px), topbar adaptativo, inicio fluido, búsqueda tipo paleta y ajustes fullscreen/compactos con chips horizontales. |
| **Código organizado** | 3 crates Rust, 16 módulos de UI (incluido `ui/pro.rs` nuevo), 1 módulo de dataset real, landing React separada en `web/`, 18 tests, 0 warnings de compilación. |
| **Landing profesional + repo** | Web React/JSX con animaciones, tilt 3D, contadores, filtros de galería y lightbox; CI para Rust y web; workflow de GitHub Pages; LICENSE MIT, guía de arquitectura y procedencia de datos. |

## Capturas reales (release 1.4.0)

| Inicio (1440×825) | Ficha RE Requiem con 29 controles reales |
|---|---|
| ![Inicio](docs/capturas/crox-v1.4-home.png) | ![Ficha](docs/capturas/crox-v1.4-ficha-juego.png) |

| Crox Pro — hero original | Crox Pro — planes y beneficios demo |
|---|---|
| ![Pro hero](docs/capturas/crox-v1.4-pro-hero.png) | ![Pro beneficios](docs/capturas/crox-v1.4-pro-beneficios.png) |

| Configuración General fullscreen | Plan Pro activo (demo local) |
|---|---|
| ![Configuración](docs/capturas/crox-v1.4-configuracion-general.png) | ![Pro activo](docs/capturas/crox-v1.4-pro-activo.png) |

| Compacto 480 px — inicio | Compacto 480 px — ficha | Compacto 480 px — Pro |
|---|---|---|
| ![Inicio 480](docs/capturas/crox-v1.4-home-compacto-480.png) | ![Ficha 480](docs/capturas/crox-v1.4-ficha-compacta-480.png) | ![Pro 480](docs/capturas/crox-v1.4-pro-compacto-480.png) |

### Comparativas en vivo Wand 12.82.0 vs Crox

- [Ficha RE Requiem: 26 mods visibles de Wand vs 29 controles reales de Crox](docs/comparativas/comparativa-wand-crox-mods-1.4.png)
- [Wand Pro original vs Crox Pro (arte propio)](docs/comparativas/comparativa-wand-crox-pro-1.4.png)
- [Inicio](docs/comparativas/comparativa-wand-crox-inicio.png), [inicio inferior](docs/comparativas/comparativa-wand-crox-inicio-inferior.png), [búsqueda](docs/comparativas/comparativa-wand-crox-busqueda.png), [ficha 1.3](docs/comparativas/comparativa-wand-crox-ficha.png), [Configuración](docs/comparativas/comparativa-wand-crox-configuracion.png) — auditoría de Crox 1.3, archivada como evidencia.

Galería completa de las 16 capturas release en [docs/capturas](docs/capturas): inicio, inicio descubrir, búsqueda, menú de perfil, General/Personalización/Accesibilidad, ficha RE Requiem, Pro hero/beneficios/activo, 480 inicio/ficha/Pro, 1024×700 y 1600×900. La landing web está en [web/](web) y sus capturas en [docs/capturas/web-crox-1.4-hero.png](docs/capturas/web-crox-1.4-hero.png) y [web-crox-1.4-pro.png](docs/capturas/web-crox-1.4-pro.png).

## Los 400 mods reales, juego por juego

| Juego | Steam AppID | Controles | Juego | Steam AppID | Controles |
|---|---:|---:|---|---:|---:|
| Monster Hunter Wilds | 2246340 | 59 | Resident Evil Requiem | 3764200 | 29 |
| FINAL FANTASY VII REBIRTH | 2909400 | 58 | FINAL FANTASY XVI | 2515020 | 26 |
| Resident Evil 4 | 2050650 | 57 | Resident Evil Village | 1196590 | 23 |
| Lost Soul Aside | 3378960 | 39 | Marvel’s Spider-Man 2 | 2651280 | 22 |
| The Last of Us Part II Remastered | 2531310 | 31 | Marvel’s Spider-Man: Miles Morales | 1817190 | 22 |
| Solo Leveling: ARISE OVERDRIVE | 2373990 | 19 | Resident Evil Revelations 2 | 287290 | 8 |
| Mafia: Definitive Edition | 1030840 | 7 | **Total** | | **400** |

Reparto: **246 toggle, 68 slider, 65 number, 10 button, 1 selection, 10 incremental**. Categorías: 128 Jugador, 76 Inventario, 73 Juego, 50 Armas, 36 Estadísticas, 32 Enemigos, 5 Física. 156 controles incluyen descripción o instrucciones.

Cómo se integró, qué se excluyó (target, loaderArgs, binarios, cuenta) y cómo se obtuvo de LevelDB está documentado en **[docs/DATA_PROVENANCE.md](docs/DATA_PROVENANCE.md)**. En resumen: se visitaron los 13 juegos en la ventana autenticada de Wand del usuario y se leyó en solo lectura el snapshot de trainers/translations que Wand guardó en su propio almacén local. No se eludió el backend (API 403/401) ni se usaron tokens.

## Crox Pro (página original y demostración local)

- **Arte propio**: `pro_hero.jpg` (1500×460), `pro_overlay.jpg`, `pro_remote.jpg` y `pro_themes.jpg` generados proceduralmente con Pillow. No usa el astronauta, caballero, logotipo ni arte de Wand.
- **Hero**: «HAZ QUE TUS JUEGOS SEAN MÁS ÉPICOS» con CTA «Empezar ahora →» y «Probar 7 días gratis».
- **Planes demo**: Mensual 5,99 USD/mes; Trimestral 14,99 USD cada 3 meses (ahorra 16 %); Anual 39,99 USD al año (ahorra 44 %, etiqueta **MÁS POPULAR**). Son precios de demostración: no hay pasarela de pago ni cargos.
- **Banners**: Controles interactivos en la app, App Remote móvil (concepto visual), Temas y sonidos.
- **Beneficios**: Mods guardados, Impulso de juego adicional (+5 Boosts demo al activar por primera vez), In-game overlay (Crox dibuja su HUD local sobre la app; no inyecta en juegos de terceros), Rol especial en Discord (marcador visual de demostración), Soporte prioritario (demo local), Sugerir ideas para mods.
- **Estado persistente**: `pro_demo_active` y `pro_plan` en `%APPDATA%/Crox/state.json`. Al desactivar la demo se limpia el estado; el botón «Probar 7 días gratis» activa el plan Trial. El topbar muestra **PRO ACTIVO** y el plan elegido.

## Crox 1.4 en funcionamiento

- **Biblioteca dinámica**: 15 juegos Steam reales detectados en este PC (13 con trainer real + Aniimo y Dota 2 con plantillas). Steam lee `libraryfolders.vdf` y `appmanifest_*.acf` y refresca cada 6 s; Epic lee manifiestos `.item`/`LauncherInstalled.dat` y está cubierto por tests sintéticos (no validado con Epic real en este PC).
- **Catálogo de 400 controles**: cada juego con trainer recibe sus controles reales por AppID; los estados 1.3 con plantillas migran automáticamente conservando mods personalizados `mod-*`, activaciones, valores, contadores y pines. Si desinstalas un juego, desaparece de Crox; si lo reinstalas, vuelve con su trainer.
- **Búsqueda tipo paleta**: clic en «Buscar» abre panel superpuesto con foco automático, filtrado de los 15 juegos instalados, sección de partidas recientes, navegación ↑/↓, Enter, Esc y clic.
- **Ficha de juego**: portada 3:4 real, fondo a pantalla completa, «Jugar/Detener» (sesión local), mods guardados, ayuda, minimapa con pines, resumen de sesión, pestañas contextuales Mapa / Mejores momentos / Sugerencias, grupos plegables, búsqueda de mods, toggles OFF/ON, sliders con valor formateado, filas de acción, hotkeys y «+ Mod» para crear controles personalizados.
- **Mapas, clips, sesiones**: mapas interactivos con pines persistentes; clips Tier A demo; sesiones locales con duración y mods usados. Sin captura real de vídeo ni overlays dentro de juegos de terceros.
- **Configuración**: overlay fullscreen fiel a Wand con rail de 7 secciones (General, Personalización, Momentos destacados, Historial de sesiones, Accesibilidad, Mi cuenta, Notificaciones), ancho de contenido ~710 px y versión visible. Incluye 13 temas/paletas, animaciones, sonido Win32, atajos, entrada de voz, guía del juego, overlays BETA, pines de destacados, accesibilidad (contraste, foco, tamaño, opacidad, reducir movimiento, texto grande 115 %) y persistencia JSON.
- **Inicio extendido**: héroes, Mis juegos, Más populares, Nuevos y actualizados, Explorar tendencias, Aspectos destacados populares con tarjetas de vídeo y Colecciones de juegos.
- **Animaciones**: carrusel de héroes suavizado, fundido entre rutas (0,20 s), apertura de paleta y respeto de `animations_enabled`/`reduce_motion`.

## Arquitectura Rust

```text
Crox/
├─ Cargo.toml                  workspace Rust (versión 1.4.0)
├─ crates/
│  ├─ crox-core/               dominio, catálogo, trainers reales, tema, almacenamiento JSON
│  │  ├─ data/trainers_real.json   13 juegos · 400 controles reales (125.856 B)
│  │  └─ src/{model,catalog,real_trainers,storage,theme,library,i18n,...}.rs
│  ├─ crox-process/            integración Windows: Steam, Epic, procesos, ventana, foco
│  └─ crox-desktop/            aplicación eframe/egui
│     └─ src/ui/              16 módulos: app, topbar, sidebar, home, library, game_detail,
│                              settings, pro, maps, clips, queue, overlay, processes,
│                              architecture, mod, art...
├─ assets/                     arte embebido (embedded/), fuentes (fonts/), iconos
├─ installer/crox.nsi          instalador NSIS (HKCU, sin UAC, crox://)
├─ docs/                       arquitectura, procedencia de datos, fidelidad, capturas
├─ web/                        landing React 19 + Vite + JSX (independiente del binario)
├─ tools/                      scripts de procedencia del arte
├─ build.ps1                   compilación GNU/MinGW offline + instalador + ZIP
└─ dist/                       artefactos de release (ignorado por git; se adjunta a Releases)
```

- **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** — responsabilidades de cada crate y módulo, flujo de datos, estado, UI, Pro, landing y build.
- **[docs/DATA_PROVENANCE.md](docs/DATA_PROVENANCE.md)** — origen y límites de los 400 mods y del arte.
- **[docs/WAND_ARCHITECTURE.md](docs/WAND_ARCHITECTURE.md)** y **[docs/VISUAL_FIDELITY.md](docs/VISUAL_FIDELITY.md)** — ingeniería inversa de Wand 12.82 y matriz de fidelidad/paridad.
- **[web/README.md](web/README.md)** — desarrollo y despliegue de la landing.

### Datos y estado

El único archivo persistente de la app es `%APPDATA%/Crox/state.json` (creado por Crox; `catalog_rev = 3`). Guarda ajustes, biblioteca reconciliada con sus mods, clips, sesiones, mapas, pines y estado Pro. No se sube nada a la nube. Crox no requiere Node.js ni la carpeta `web/` para funcionar.

### Procedencia del arte

Las 4 imágenes Pro y el logo CROX son originales. El arte de juegos (portadas, héroes, iconos y 4 capturas de destacados) pertenece a sus editores y se usa para identificar los juegos de la biblioteca. Las fuentes Inter están bajo SIL OFL; ver [assets/README.md](assets/README.md).

## Compilar y probar

Requisitos en Windows: Rust estable y toolchain `x86_64-pc-windows-gnu` con MinGW en el PATH (el script usa la ruta local de desarrollo; ajústala o elimina `--offline` si compilas con crates.io).

```powershell
# tests (18: 9 core, 5 process, 4 desktop)
cargo test --workspace --target x86_64-pc-windows-gnu --offline

# compilar release
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1 -Release

# instalador NSIS + ZIP portable
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1 -Installer
```

Tamaño del binario release 1.4.0 medido: **10.550.784 bytes (10,55 MB)**. Consumo de memoria al arrancar con 15 juegos y 400 controles: **124–136 MB de RAM de trabajo** (medido con `WorkingSet64` en release y en la instalación limpia; ~127 MB tras cerrar Ajustes). Wand 12.82 usa Electron con varios procesos y ~1,3 GB en disco.

Para QA visual de tamaños: `CROX_WINDOW_SIZE=480x640` o argumento `--size=480x640` (rango 360–3840 × 480–2160); `CROX_PRO_SCROLL=<px>` inicia la página Pro desplazada a esa posición para capturas repetibles. Ambas son variables opcionales de diagnóstico.

### Landing web

```powershell
cd web
npm install
npm run build      # genera web/dist (React + Vite)
npm run preview    # vista local
```

CI: [.github/workflows/ci.yml](.github/workflows/ci.yml) (Rust + web). GitHub Pages: [.github/workflows/pages.yml](.github/workflows/pages.yml).

## Validación de la release 1.4.0

- 18/18 tests pasan; 0 warnings de compilación; `cargo check` OK.
- Instalador instalado en `%LOCALAPPDATA%\Crox` con `/S`; versión de registro `1.4.0`; EXE instalado coincide en SHA-256 con el binario release.
- Pruebas funcionales: paleta de búsqueda (filtra «resident» → 4 juegos), toggle de mod, slider/stepper, «Aplicar», Jugar/Detener, pestañas contextuales, crear mod personalizado, Configuración y persistencia, notificaciones que silencian toasts informativos, Pro: elegir plan, cambiar plan, desactivar, estado persistente, y responsive 1440/1280/1024/820/640/480/1600.
- Créditos de arte y código: ver [assets/README.md](assets/README.md), [tools/README.md](tools/README.md) y [LICENSE](LICENSE).

## Límites conocidos (sin adornos)

1. **No hay ejecución de trucos dentro de juegos**: Crox modela y guarda los 400 controles reales, pero no inyecta código ni descarga los binarios de trainer. La API autenticada de Wand/WeMod no fue eludida. El análisis en vivo de Revelations 2 (DLL que Wand carga dentro del juego, trainer descargado, orden RPC y caída observada) está documentado en [docs/RUNTIME_ANALYSIS_REVELATIONS2.md](docs/RUNTIME_ANALYSIS_REVELATIONS2.md); no se redistribuye ningún binario ajeno.
2. **Crox Pro es demo local**: sin pagos, sin suscripciones reales, sin backend de cuentas. Roles de Discord, App Remote móvil y soporte prioritario son presentaciones de producto y estado local, etiquetados como demo.
3. **Biblioteca Epic** no se validó con un juego real en este equipo (solo tests sintéticos). Los 15 juegos visibles son Steam.
4. **Feed y contenido remoto**: los héroes/populares de inicio son una selección local embebida; no hay feed online en vivo como el de Wand. Los clips no son vídeos grabados de juegos reales.
5. **Crox no está afiliado a Wand, WeMod, Steam ni Epic.** La página Pro y el arte propios no replican la marca Wand; los nombres y descripciones de los controles pertenecen a sus autores originales.
