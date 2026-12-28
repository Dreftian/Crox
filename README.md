# Crox 1.5.0

**Tus juegos. Tus mods. Sin límites.**  
Aplicación de escritorio nativa para Windows escrita en **Rust** (egui/eframe), con una landing web en **React + JSX** y una página **Crox Pro** original. Inspirada en la experiencia de usuario de Wand 12.82.0, sin Electron ni dependencias de su backend.

[![Release](https://img.shields.io/badge/release-v1.5.0-39d8d9)](https://github.com/Dreftian/Crox/releases/tag/v1.5.0)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B%20%7C%20Windows%20x64-ea5b1c)](https://github.com/Dreftian/Crox)
[![Tests](https://img.shields.io/badge/tests-21%20passing-34d399)](https://github.com/Dreftian/Crox/actions)
[![License](https://img.shields.io/badge/license-MIT-7c5cff)](LICENSE)

- **Repositorio:** https://github.com/Dreftian/Crox
- **Landing (GitHub Pages):** https://dreftian.github.io/Crox/
- **Descargar instalador:** [Crox-Setup-1.5.0.exe](https://github.com/Dreftian/Crox/releases/download/v1.5.0/Crox-Setup-1.5.0.exe) — tamaños y SHA-256 exactos en la página de la release
- **ZIP portable:** [Crox-1.5.0-portable-win64.zip](https://github.com/Dreftian/Crox/releases/download/v1.5.0/Crox-1.5.0-portable-win64.zip)

> ### Estado real de los mods en Crox 1.5.0 (leer primero)
> Crox 1.5 deja de fingir. Incorpora un **motor de memoria nativo en Rust** que, en **Resident Evil Revelations 2 (Steam v5.00, x86)**, aplica de verdad **3 controles verificados**:
> - **Salud ilimitada** — mantiene la vida de ambos jugadores al máximo (probado: Jugador 1 540→1000/1000; tras simular daño a 500, el tick la restaura a 1000).
> - **BP ilimitados** — escribe 9.999.999 (probado: 757.969 → 9.999.999).
> - **Oro ilimitado** — escribe 9.999.999 como entero de 64 bits (probado: 956.575 → 9.999.999).
>
> Los otros **5 controles de RE Revelations 2** (Sin Recargar, Objetos ilimitados, Matar Rápido, Puntos de Habilidad y Mega XP) y los controles de **los otros 12 juegos con trainer** siguen siendo metadatos locales: **no se presentan como ON** y la app muestra un error honesto si intentas activarlos. No hay perfiles de memoria para esos juegos todavía. Crox **no usa DLL de Wand/WeMod, no elude autenticación ni pagos y no inyecta código en el juego**. Crox Pro es una demostración local sin cobros.

---

## Novedades de Crox 1.5.0

| Área | Qué incluye |
|---|---|
| **Motor de memoria real (Rust)** | Nuevo `crates/crox-process/src/runtime.rs`: abre el proceso del juego, valida módulo/versión y rango de memoria, resuelve cadenas de punteros x86, escribe con `WriteProcessMemory` y verifica con `ReadProcessMemory`. Perfil versionado de RE Revelations 2 (Steam AppID 287290, `rerev2.exe`, imagen 18.939.904 B). Tick de reaplicación ≥60 ms y parada limpia. |
| **Solo se marca ON lo aplicado** | `set_mod_toggle` es el único camino para toggles (UI, hotkeys F1–F9 y remoto). Sin sesión o sin parche verificado: permanece OFF con toast de error. Al detener la sesión se desactivan los parches y se limpian los ON fantasma heredados de 1.4. |
| **Evidencia en vivo** | Probado sobre el juego real del usuario (PID 20004, pausa, Steam v5.00 x86): salud, BP y Oro cambiaron en memoria y se releyeron con una sonda independiente. La prueba completa está en [docs/MEMORY_ENGINE.md](docs/MEMORY_ENGINE.md). |
| **Mapas interactivos renovados** | Zoom 100–400 % con rueda y botones, arrastre para desplazar, restablecer vista, terreno procedural determinista por juego (bloques, plazas, río, caminos, zonas), brújula, escala dinámica, pins por categoría, búsqueda por nombre/categoría/notas, atenuado de no coincidentes, "⌖ Centrar" y edición/creación/borrado de marcadores persistentes. |
| **Resto de 1.4 conservado** | Biblioteca dinámica Steam (15 juegos detectados; Epic por tests sintéticos), 400 controles reales de 13 trainers, búsqueda tipo paleta, ficha inmersiva, Configuración fullscreen y compacta, 13 temas, responsive 480–1600 px, página Crox Pro original y landing React/JSX. |
| **Más código y pruebas** | 21 tests pasando (9 core, 5 process, 7 desktop), 0 warnings; nuevo `docs/MEMORY_ENGINE.md`; landing actualizada a 1.5.0. |

## Capturas de Crox 1.5.0

| Motor real conectado: Salud ilimitada aplicada | Mapas interactivos: zoom, búsqueda y terreno procedural |
|---|---|
| ![Motor real](docs/capturas/crox-v1.5-motor-real.png) | ![Mapa interactivo](docs/capturas/crox-v1.5-mapa-interactivo.png) |

Capturas de interfaz de la release 1.4/1.5 (se conservan en `docs/capturas/` porque la UI base no cambió):

| Inicio 1440×825 | Ficha RE Requiem con 29 controles reales |
|---|---|
| ![Inicio](docs/capturas/crox-v1.4-home.png) | ![Ficha](docs/capturas/crox-v1.4-ficha-juego.png) |

| Crox Pro original | Pro: beneficios demo | Configuración General fullscreen |
|---|---|---|
| ![Pro hero](docs/capturas/crox-v1.4-pro-hero.png) | ![Pro beneficios](docs/capturas/crox-v1.4-pro-beneficios.png) | ![Configuración](docs/capturas/crox-v1.4-configuracion-general.png) |

| Pro activo (demo local) | Inicio 480 px | Ficha 480 px |
|---|---|---|
| ![Pro activo](docs/capturas/crox-v1.4-pro-activo.png) | ![Inicio 480](docs/capturas/crox-v1.4-home-compacto-480.png) | ![Ficha 480](docs/capturas/crox-v1.4-ficha-compacta-480.png) |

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
├─ Cargo.toml                  workspace Rust (versión 1.5.0)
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
- **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** — crates, flujo de datos, estado, UI, Pro y landing.
- **[docs/DATA_PROVENANCE.md](docs/DATA_PROVENANCE.md)** — origen y límites de los 400 controles.
- **[docs/WAND_ARCHITECTURE.md](docs/WAND_ARCHITECTURE.md)** / **[docs/VISUAL_FIDELITY.md](docs/VISUAL_FIDELITY.md)** — investigación de Wand 12.82 y paridad visual.
- **[web/README.md](web/README.md)** — landing React/JSX: desarrollo, build y despliegue.

El estado persistente es `%APPDATA%/Crox/state.json` (`catalog_rev = 3`): ajustes, biblioteca, mods, clips, sesiones, mapas, pines y estado Pro. No se sube nada a la nube. Crox no necesita Node.js ni `web/` para ejecutarse.

## Crox Pro y Crox 1.4 (conservado)

- **Pro original**: arte cósmico propio (no usa astronauta, caballero ni logotipo de Wand), 3 planes demo (Mensual 5,99 USD; Trimestral 14,99 USD; Anual 39,99 USD), 3 banners y 6 beneficios etiquetados como demostración. Estado local `pro_demo_active`/`pro_plan`; al activar por primera vez suma +5 Boosts. Sin pasarela de pago ni cargos.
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

Para QA visual: `CROX_WINDOW_SIZE=480x640` o `--size=480x640`; `CROX_PRO_SCROLL=<px>`. Landing: `cd web; npm install; npm run build; npm run preview`. CI: `.github/workflows/ci.yml`; Pages: `.github/workflows/pages.yml`.

## Validación de Crox 1.5.0

- **21/21 tests pasan; 0 warnings**; `cargo check` OK.
- **Pruebas reales sobre RE Revelations 2 (PID 20004, Steam v5.00 x86, juego en pausa)**:
  - Sin sesión: activar Salud → error, permanece OFF.
  - Con Jugar: motor conectado, «3 mods con parche verificado en memoria» (antes de retirar SP se mostraron 4; la versión final expone 3).
  - Salud ilimitada: 540→1000/1000 (J1) y 700/700 (J2); daño simulado a 500 se restaura a 1000 en <0,15 s.
  - BP ilimitados: 757.969→9.999.999; Oro ilimitado: 956.575→9.999.999 (sonda independiente de solo lectura).
  - Sin Recargar y Puntos de Habilidad: bloqueados honestamente; el candidato de SP se restauró a su valor original 20 al no estar validado en la UI.
  - Nota: el juego del usuario quedó con Salud al máximo y BP/Oro en 9.999.999 por estas pruebas; proceso 20004 siguió abierto.
- **Mapas**: probados zoom 100→150 %, arrastre, búsqueda «lago» (2 de 3 pines, el no coincidente se atenúa), restablecer y centrar.
- **Release final 1.5.0**: exe 10.614.272 B SHA-256 `781BA9B3E227E4C7FDB24523F22D9161BA90CED303BE530B7D0D2B39BD274D25`; Setup 17.750.992 B SHA-256 `E548B3178AB01BEFAE16C1FE946F49C14A441B4E854C87BD324C5FB8A64FDAE7`; ZIP 18.917.346 B SHA-256 `41B7BF8892756FDEFC439D644E9778F7941B1B31490B6420AD644C55E8FD908F`. Instalado con `/S`: registro 1.5.0, EXE instalado con hash idéntico, 17 capturas y `MEMORY_ENGINE.md`; RAM ~124 MB al arrancar; estado limpio con 15 juegos.

## Límites conocidos (sin adornos)

1. **Cobertura real actual: 3 mods de 1 juego**. Solo Resident Evil Revelations 2 Steam v5.00 x86 tiene perfil y parches verificados. Los otros 12 juegos y 5 mods de RE2 siguen siendo metadatos; la UI bloquea su activación. No se afirma funcionamiento en el resto del catálogo.
2. **Sin hooks ni inyección**: Sin Recargar, Objetos ilimitados, Matar Rápido y Mega XP necesitarían hooks/parches de código x86 propios, aún no implementados. No se copian DLL empaquetadas de Wand/WeMod ni se elude su backend autenticado.
3. **Versión concreta**: los offsets son fijos para la build x86 de RE Revelations 2 probada (Steam v5.00, PE TimeDateStamp 0x5C9057AC, imagen 18.939.904 B). Otra build u online/anti-cheat no están soportados; Crox valida el tamaño de imagen antes de escribir. Usar solo en partida offline y bajo cuenta propia.
4. **Riesgos**: escribir memoria puede alterar el guardado o la nube de Steam; úsalo bajo tu cuenta y riesgo. El tick de ~60 ms reduce el daño recibido pero no garantiza inmunidad absoluta entre ticks frente a golpes letales.
5. **Crox Pro es demo local**: sin pagos, backend de cuentas, Discord real ni App Remote real. Clips, sesiones y mapas son locales; el terreno de mapas es procedural y no reproduce los mapas originales de cada juego.
6. **Biblioteca Epic** sin validar con juego real en este PC; feed de inicio local, no online. Crox no está afiliado a Wand, WeMod, Steam ni Epic.

Créditos de arte, fuentes y datos: [assets/README.md](assets/README.md), [tools/README.md](tools/README.md), [LICENSE](LICENSE).
