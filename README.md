# Crox 1.6.0

**Tus juegos. Tus mods. Sin límites.**  
Aplicación de escritorio nativa para Windows escrita en **Rust** (egui/eframe), con una landing web en **React + JSX** y una página **Crox Pro** original. Inspirada en la experiencia de usuario de Wand 12.82.0, sin Electron ni dependencias de su backend.

[![Release](https://img.shields.io/badge/release-v1.6.0-39d8d9)](https://github.com/Dreftian/Crox/releases/tag/v1.6.0)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B%20%7C%20Windows%20x64-ea5b1c)](https://github.com/Dreftian/Crox)
[![Tests](https://img.shields.io/badge/tests-21%20passing-34d399)](https://github.com/Dreftian/Crox/actions)
[![License](https://img.shields.io/badge/license-MIT-7c5cff)](LICENSE)

- **Repositorio:** https://github.com/Dreftian/Crox
- **Landing (GitHub Pages):** https://dreftian.github.io/Crox/
- **Descargar instalador:** [Crox-Setup-1.6.0.exe](https://github.com/Dreftian/Crox/releases/download/v1.6.0/Crox-Setup-1.6.0.exe) — tamaños y SHA-256 exactos en la página de la release
- **ZIP portable:** [Crox-1.6.0-portable-win64.zip](https://github.com/Dreftian/Crox/releases/download/v1.6.0/Crox-1.6.0-portable-win64.zip)

> ### Estado real de los mods en Crox 1.6.0 (leer primero)
> Crox 1.5 deja de fingir. Incorpora un **motor de memoria nativo en Rust** que, en **Resident Evil Revelations 2 (Steam v5.00, x86)**, aplica de verdad **3 controles verificados**:
> - **Salud ilimitada** — mantiene la vida de ambos jugadores al máximo (probado: Jugador 1 540→1000/1000; tras simular daño a 500, el tick la restaura a 1000).
> - **BP ilimitados** — escribe 9.999.999 (probado: 757.969 → 9.999.999).
> - **Oro ilimitado** — escribe 9.999.999 como entero de 64 bits (probado: 956.575 → 9.999.999).
>
> Los otros **5 controles de RE Revelations 2** (Sin Recargar, Objetos ilimitados, Matar Rápido, Puntos de Habilidad y Mega XP) y los controles de **los otros 12 juegos con trainer** siguen siendo metadatos locales: **no se presentan como ON** y la app muestra un error honesto si intentas activarlos. No hay perfiles de memoria para esos juegos todavía. Crox **no usa DLL de Wand/WeMod, no elude autenticación ni pagos y no inyecta código en el juego**. Crox Pro es una demostración local sin cobros.

---

## Novedades de Crox 1.6.0

| Área | Qué incluye |
|---|---|
| **Splash animado original** | Pantalla de carga propia con auroras, partículas, wordmark CROX, lema «Tu juego, tus reglas.», spinner, barra de progreso y fundido; se salta con `CROX_SKIP_SPLASH=1` (QA) o ajusta con `CROX_SPLASH_MS`. |
| **Mapas: galería + explorador** | Catálogo de mapas con 13 juegos, arte cartográfico original embebido, búsqueda, filtros (Todos/Favoritos/Teletransportación/Posición en vivo), orden y vistas cuadrícula/lista. Explorador con panel de progreso de descubrimiento, selector de mapas, ocultar todo / solo teletransporte / solo no encontrados, listas de verificación por categoría, búsqueda de pines, zoom 100–450 %, arrastrar, centrar, marcar encontrado, pines propios persistentes e insignias. |
| **Mejores momentos** | «Popular en la comunidad» con 4 tarjetas de ejemplo (arte de Steam; sin backend social) y vista previa modal; «Tus mejores momentos» con búsqueda, filtros Tier A/B, favoritos, cuadrícula/lista, agrupación por juego, registro manual de highlights, detalle local y exportación real de copia de seguridad JSON a `%APPDATA%\Crox\backups\clips-backup.json`. |
| **Pulse** | Votación con Boosts local y persistente, podio 1–3 + filas 4–6 con arte, pestañas Juegos/Ideas, filtros Más votados/Próximamente/Tus votos/Actualizado recientemente, saldo y ganancia semanal, recompensa diaria (+8 Boosts, una vez al día UTC), racha de 5 días, invitación (copia enlace) y explicación honesta de límites. |
| **Crox Pro ampliado** | 9 tarjetas ilustradas con arte original (controles, sin límite de tiempo, Remote demo, temas, organización, sin anuncios, Nitro como referencia no incluida, mods guardados, «Y mucho más»), 8 beneficios y 3 planes demo; deja claro que no hay cobros ni backend. |
| **Investigación de trainers faltantes** | Nuevo [docs/TRAINERS_RESEARCH_1.6.md](docs/TRAINERS_RESEARCH_1.6.md): 19 tablas CE públicas descargadas, RVAs verificados para 4 hooks de RE2, diseño de motor x86/x64 con `iced-x86`, AOB scanner, rollback y estimación realista para los otros 12 juegos. **No se ejecutaron hooks nuevos**: los mods funcionales siguen siendo los 3 verificados de RE2. |
| **Resto conservado** | Motor de memoria real (Salud, BP, Oro en RE Revelations 2), 400 controles de 13 juegos, biblioteca dinámica, ficha inmersiva, configuración de 7 secciones, 13 temas y landing React/JSX. 21 tests pasando, 0 warnings. |

## Capturas de Crox 1.6.0

| Splash original | Inicio 1440×825 |
|---|---|
| ![Splash](docs/capturas/crox-v1.6-splash.png) | ![Inicio](docs/capturas/crox-v1.6-home.png) |

| Mapas: galería | Mapas: explorador RE4 |
|---|---|
| ![Mapas](docs/capturas/crox-v1.6-mapas.png) | ![Explorador](docs/capturas/crox-v1.6-mapa-explorador.png) |

| Mejores momentos | Pulse |
|---|---|
| ![Mejores momentos](docs/capturas/crox-v1.6-mejores-momentos.png) | ![Pulse](docs/capturas/crox-v1.6-pulse.png) |

| Crox Pro 1.6 | Pro: tarjetas y beneficios |
|---|---|
| ![Pro hero](docs/capturas/crox-v1.6-pro-hero.png) | ![Pro beneficios](docs/capturas/crox-v1.6-pro-beneficios.png) |

| Motor real conectado (RE2): Salud aplicada | Mapa táctico de la versión 1.5 |
|---|---|
| ![Motor real](docs/capturas/crox-v1.5-motor-real.png) | ![Mapa interactivo](docs/capturas/crox-v1.5-mapa-interactivo.png) |

Capturas base adicionales de 1.4 (se conservan): [inicio](docs/capturas/crox-v1.4-home.png), [ficha RE Requiem](docs/capturas/crox-v1.4-ficha-juego.png), [búsqueda](docs/capturas/crox-v1.4-busqueda.png), [Configuración General](docs/capturas/crox-v1.4-configuracion-general.png), [Pro activo](docs/capturas/crox-v1.4-pro-activo.png), [inicio 480](docs/capturas/crox-v1.4-home-compacto-480.png), [ficha 480](docs/capturas/crox-v1.4-ficha-compacta-480.png).

Comparativas en vivo Wand 12.82.0 vs Crox: [mods de RE Requiem](docs/comparativas/comparativa-wand-crox-mods-1.4.png), [Pro original](docs/comparativas/comparativa-wand-crox-pro-1.4.png), [inicio](docs/comparativas/comparativa-wand-crox-inicio.png), [inicio inferior](docs/comparativas/comparativa-wand-crox-inicio-inferior.png), [búsqueda](docs/comparativas/comparativa-wand-crox-busqueda.png), [Configuración](docs/comparativas/comparativa-wand-crox-configuracion.png).

## Cómo funciona el motor real de Crox 1.5

1. **Jugar / Detener** en la ficha de RE Revelations 2 crea la sesión de Crox y busca `rerev2.exe`. Si ya está abierto (aunque lo hayas lanzado desde Steam), se conecta a su PID; si no, lo lanza vía Steam.
2. `NativeRuntime::attach` comprueba que el módulo principal mida **18.939.904 bytes** (build Steam v5.00 x86). Si no coincide, rechaza con error y no escribe nada.
3. Cada mod verificado tiene una operación `MemoryOp` asociada:
   - Salud: dos cadenas `[0x1167EAC, 0x20/0x24, 0x1A08]` (y máximo en `+0x1A0C`); escribe max si `0 < hp < max`; nunca resucita un 0.
   - BP: cadena `[0x117D120, 0xE88]`, i32 → 9.999.999.
   - Oro: cadena `[0x117D120, 0xBA08]`, i64 → 9.999.999.
4. Al activar un toggle se escribe, se relee y solo entonces se muestra ON; un hilo lógico de la UI reaplica los parches cada ~60 ms mientras haya sesión. Al pulsar **Detener**, todos los toggles vuelven a OFF y se deja de escribir.
5. No se carga ninguna DLL en el juego, no hay hook de código ni overlay inyectado. Por eso los mods que requieren hooks (Sin Recargar, Objetos, Matar Rápido…) no se anuncian como funcionales.

Detalles, direcciones verificadas, riesgos y evidencias: **[docs/MEMORY_ENGINE.md](docs/MEMORY_ENGINE.md)**. Investigación previa de lo que hace Wand al lanzar e inyectar (tophat, TrainerLib, auxiliar, caída observada): [docs/RUNTIME_ANALYSIS_REVELATIONS2.md](docs/RUNTIME_ANALYSIS_REVELATIONS2.md).

## Los 400 controles reales, juego por juego

| Juego | Steam AppID | Controles | ¿Aplica memoria en 1.5? |
|---|---:|---:|---|
| Monster Hunter Wilds | 2246340 | 59 | No (solo metadatos, ON bloqueado) |
| FINAL FANTASY VII REBIRTH | 2909400 | 58 | No |
| Resident Evil 4 | 2050650 | 57 | No |
| Lost Soul Aside | 3378960 | 39 | No |
| The Last of Us Part II Remastered | 2531310 | 31 | No |
| Resident Evil Requiem | 3764200 | 29 | No |
| FINAL FANTASY XVI | 2515020 | 26 | No |
| Resident Evil Village | 1196590 | 23 | No |
| Marvel's Spider-Man 2 | 2651280 | 22 | No |
| Marvel's Spider-Man: Miles Morales | 1817190 | 22 | No |
| Solo Leveling: ARISE OVERDRIVE | 2373990 | 19 | No |
| **Resident Evil Revelations 2** | **287290** | **8** | **3 verificados: Salud, BP, Oro** (5 bloqueados) |
| Mafia: Definitive Edition | 1030840 | 7 | No |
| **Total** | | **400** | **3 con escritura real verificada** |

Reparto: 246 toggle, 68 slider, 65 number, 10 button, 1 selection, 10 incremental. Cómo se obtuvieron los metadatos de la caché local de Wand sin eludir su API: **[docs/DATA_PROVENANCE.md](docs/DATA_PROVENANCE.md)**.

## Arquitectura Rust y web

```text
Crox/
├─ Cargo.toml                  workspace Rust (versión 1.6.0)
├─ crates/
│  ├─ crox-core/               dominio, catálogo, trainers reales, tema, almacenamiento JSON
│  │  ├─ data/trainers_real.json   13 juegos · 400 controles reales (125.856 B)
│  │  └─ src/{model,catalog,real_trainers,storage,theme,trainer,i18n}.rs
│  ├─ crox-process/            Windows: memoria real (runtime.rs), Steam, Epic, procesos, ventana
│  └─ crox-desktop/            eframe/egui: app.rs + 16 módulos en src/ui/
├─ assets/                     arte embebido (embedded/), fuentes (fonts/), iconos
├─ installer/crox.nsi          instalador NSIS (HKCU, sin UAC, crox://)
├─ docs/                       MEMORY_ENGINE, RUNTIME_ANALYSIS, ARCHITECTURE, DATA_PROVENANCE,
│                              WAND_ARCHITECTURE, VISUAL_FIDELITY, capturas/
├─ web/                        landing React 19 + Vite + JSX (independiente del binario)
├─ build.ps1                   compilación GNU/MinGW offline + instalador + ZIP
└─ dist/                       artefactos de release (ignorado por git; se adjunta a Releases)
```

- **[docs/MEMORY_ENGINE.md](docs/MEMORY_ENGINE.md)** — motor real, perfil RE2, API, pruebas y límites.
- **[docs/TRAINERS_RESEARCH_1.6.md](docs/TRAINERS_RESEARCH_1.6.md)** — investigación 1.6 de tablas públicas, hooks x86 restantes de RE2 y hoja de ruta para más juegos.
- **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** — crates, flujo de datos, estado, UI, Pro y landing.
- **[docs/DATA_PROVENANCE.md](docs/DATA_PROVENANCE.md)** — origen y límites de los 400 controles.
- **[docs/WAND_ARCHITECTURE.md](docs/WAND_ARCHITECTURE.md)** / **[docs/VISUAL_FIDELITY.md](docs/VISUAL_FIDELITY.md)** — investigación de Wand 12.82 y paridad visual.
- **[web/README.md](web/README.md)** — landing React/JSX: desarrollo, build y despliegue.

El estado persistente es `%APPDATA%/Crox/state.json` (`catalog_rev = 3`): ajustes, biblioteca, mods, clips, sesiones, mapas, pines y estado Pro. No se sube nada a la nube. Crox no necesita Node.js ni `web/` para ejecutarse.

## Crox Pro, Crox Pulse y Crox 1.6

- **Pro original**: arte cósmico propio (no usa astronauta, caballero ni logotipo de Wand), 3 planes demo (Mensual 5,99 USD; Trimestral 14,99 USD; Anual 39,99 USD), 9 tarjetas ilustradas y 8 beneficios etiquetados como demostración. Estado local `pro_demo_active`/`pro_plan`; al activar por primera vez suma +5 Boosts. Sin pasarela de pago ni cargos.
- **Interfaz**: búsqueda tipo paleta, ficha inmersiva con portada, pestañas contextuales, Configuración fullscreen/compacta de 7 secciones, 13 temas, animaciones y responsive 480–1600 px.
- **Biblioteca**: 15 juegos Steam reales en este PC (13 con trainer + Aniimo y Dota 2 con plantillas). Epic cubierto por tests sintéticos; no validado con un juego real aquí.

## Compilar, probar y empaquetar

Requisitos en Windows: Rust estable y toolchain `x86_64-pc-windows-gnu` con MinGW en el PATH (el script usa la ruta local de desarrollo; ajústala o elimina `--offline` si compilas con crates.io).

```powershell
# tests (21: 9 core, 5 process, 7 desktop)
cargo test --workspace --target x86_64-pc-windows-gnu --offline

# compilar release
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1 -Release

# instalador NSIS + ZIP portable
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1 -Installer
```

Para QA visual: `CROX_WINDOW_SIZE=480x640` o `--size=480x640`; `CROX_PRO_SCROLL=<px>`; `CROX_SPLASH_MS=<ms>`; `CROX_SKIP_SPLASH=1`. Landing: `cd web; npm install; npm run build; npm run preview`. CI: `.github/workflows/ci.yml`; Pages: `.github/workflows/pages.yml`.

## Validación de Crox 1.6.0

- **21/21 tests pasan; 0 warnings**; `cargo check` OK.
- **Pruebas reales sobre RE Revelations 2 (PID 20004, Steam v5.00 x86, juego en pausa)**:
  - Sin sesión: activar Salud → error, permanece OFF.
  - Con Jugar: motor conectado, «3 mods con parche verificado en memoria» (antes de retirar SP se mostraron 4; la versión final expone 3).
  - Salud ilimitada: 540→1000/1000 (J1) y 700/700 (J2); daño simulado a 500 se restaura a 1000 en <0,15 s.
  - BP ilimitados: 757.969→9.999.999; Oro ilimitado: 956.575→9.999.999 (sonda independiente de solo lectura).
  - Sin Recargar y Puntos de Habilidad: bloqueados honestamente; el candidato de SP se restauró a su valor original 20 al no estar validado en la UI.
  - Nota: el juego del usuario quedó con Salud al máximo y BP/Oro en 9.999.999 por estas pruebas; proceso 20004 siguió abierto.
- **UI 1.6 probada en debug (1440×825)**: splash animado y transición a inicio; mapa RE4 con 438 pines, zoom 100→125→150 %, arrastre, ocultar categorías, modo Solo teletransporte (12 visibles), checklist y selección; Mejores momentos con búsqueda, lista/cuadrícula, agrupación por juego, modal de comunidad y backup real `clips-backup.json` (584 B, 2 clips); Pulse con Boost (5→4, Guildrun 87.439→87.440, voto persistente), recompensa diaria (+8, racha 1), filtros «Tus votos»/«Próximamente» y pestaña Ideas; Pro 1.6 con 9 tarjetas en cuadrícula 3×3 y 8 beneficios. Se corrigieron durante QA: desbordes de texto en Pro 480, solapamiento de cabecera en Mejores momentos, botones «Ver ficha» y tarjetas Pro en fila, y un pánico por overflow aritmético en RNG de mapas (corregido con `wrapping_add`).
- **Release final 1.6.0**: exe release medido ~12,31 MB, Setup ~12,46 MB y ZIP portable ~13,56 MB; los tamaños y SHA-256 exactos se publican en la página de la release. Suite: 21/21 tests, 0 warnings. Capturas 1.6 verificadas en `docs/capturas/`: splash, home, mapas (galería + explorador), mejores momentos, pulse y pro (hero + tarjetas).

## Límites conocidos (sin adornos)

1. **Cobertura real actual: 3 mods de 1 juego**. Solo Resident Evil Revelations 2 Steam v5.00 x86 tiene perfil y parches verificados. Los otros 12 juegos y 5 mods de RE2 siguen siendo metadatos; la UI bloquea su activación. No se afirma funcionamiento en el resto del catálogo.
2. **Sin hooks ni inyección**: Sin Recargar, Objetos ilimitados, Matar Rápido y Mega XP necesitarían hooks/parches de código x86 propios, aún no implementados. No se copian DLL empaquetadas de Wand/WeMod ni se elude su backend autenticado.
3. **Versión concreta**: los offsets son fijos para la build x86 de RE Revelations 2 probada (Steam v5.00, PE TimeDateStamp 0x5C9057AC, imagen 18.939.904 B). Otra build u online/anti-cheat no están soportados; Crox valida el tamaño de imagen antes de escribir. Usar solo en partida offline y bajo cuenta propia.
4. **Riesgos**: escribir memoria puede alterar el guardado o la nube de Steam; úsalo bajo tu cuenta y riesgo. El tick de ~60 ms reduce el daño recibido pero no garantiza inmunidad absoluta entre ticks frente a golpes letales.
5. **Crox Pro es demo local**: sin pagos, backend de cuentas, Discord real ni App Remote real. Clips, sesiones y mapas son locales; el terreno de mapas es procedural y no reproduce los mapas originales de cada juego.
6. **Biblioteca Epic** sin validar con juego real en este PC; feed de inicio local, no online. Crox no está afiliado a Wand, WeMod, Steam ni Epic.

Créditos de arte, fuentes y datos: [assets/README.md](assets/README.md), [tools/README.md](tools/README.md), [LICENSE](LICENSE).
