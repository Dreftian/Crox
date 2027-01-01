<div align="center">

<img src="docs/media/crox-hero.gif" alt="Recorrido animado por Crox 1.17.0" width="860">

# CROX

**Tus juegos. Tus mods. Sin límites.**

Launcher y biblioteca de mods nativo para Windows, escrito en **Rust** con `egui`/`eframe`. Sin Electron, sin navegador empaquetado y sin cuentas obligatorias.

<a href="https://github.com/Dreftian/Crox/releases/tag/v1.17.0"><img src="https://img.shields.io/badge/release-v1.17.0-e7ff0c?style=for-the-badge&labelColor=111318" alt="Release v1.17.0"></a>
<img src="https://img.shields.io/badge/Rust-1.80%2B-dea584?style=for-the-badge&logo=rust&logoColor=white&labelColor=111318" alt="Rust">
<img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-35c8ff?style=for-the-badge&logo=windows11&logoColor=white&labelColor=111318" alt="Windows x64">
<img src="https://img.shields.io/badge/tests-46%20OK-3ddc84?style=for-the-badge&labelColor=111318" alt="46 tests">

**[⬇️ Descargar](#-descarga) · [🧩 Funciones](#-qué-incluye) · [📚 Docs](#-documentación)**

</div>

---

## 📥 Descarga

| Instalador recomendado | Versión portátil |
|:---|:---|
| **[Crox-Setup-1.17.0.exe](https://github.com/Dreftian/Crox/releases/download/v1.17.0/Crox-Setup-1.17.0.exe)**<br>Instala por usuario en `%LOCALAPPDATA%\Crox` | **[Crox-1.17.0-portable-win64.zip](https://github.com/Dreftian/Crox/releases/download/v1.17.0/Crox-1.17.0-portable-win64.zip)**<br>Descomprime y ejecuta `crox-desktop.exe` |

- Windows 10/11 **x64** · no requiere administrador · datos locales en `%APPDATA%\Crox`.
- Binario `crox-desktop.exe` (15.281.152 bytes) · SHA-256 `5C7055B974EBA1ABD8740E283A34E437514BD205A908CF29412E3DD51AB62D9E`.
- Los hashes de todos los artefactos están en las notas de la [release v1.17.0](https://github.com/Dreftian/Crox/releases/tag/v1.17.0).

## 🎬 Un vistazo

| | |
|:---:|:---:|
| ![Inicio](docs/media/home.jpg) **Inicio** — hero animado, Mis juegos, Más populares y Novedades | ![Biblioteca](docs/media/library.jpg) **Biblioteca** — rejilla o lista, filtros, favoritos, A-Z |
| ![Ficha de juego](docs/media/game-detail.jpg) **Ficha de juego** — mods, atajos, guía y mapa lateral | ![Panel de vídeo](docs/media/video-panel.jpg) **Vídeo y créditos** — captura, duración, configuración y sugerencias |
| ![Mapas tácticos](docs/media/maps.jpg) **Mapas interactivos** — explorador táctico, progreso real y pines | ![Mejores momentos](docs/media/clips.jpg) **Mejores momentos** — capturas, filtros, copia y vista previa |
| ![Pulse](docs/media/pulse.jpg) **Pulse** — votos, Boost, racha diaria y recompensas | ![Crox Pro](docs/media/pro.jpg) **Crox Pro** — planes, reseñas, tabla comparativa y FAQ |

## 🧩 Qué incluye

- **Inicio y Biblioteca**: carrusel de 5 juegos, colecciones por plataforma/género, búsqueda global con partidas recientes, 13 juegos con portada y ficha, vistas rejilla/lista y orden/filtros en la barra lateral.
- **Ficha de juego**: mods agrupados (interruptores, atajos simples y dobles, sliders numéricos con stepper, pines, info), «Jugar» + menú de fuentes, campana de seguimiento, «Mods guardados», Ayuda y «Más opciones» con toggles reales, pestañas Mapa / Mejores momentos / Sugerencias.
- **Mapas tácticos**: catálogo de 8 juegos con mapas (RE Requiem, RE4, RE2, FFVII Rebirth, Spider-Man 2, Mafia DE, Lost Soul Aside…), explorador con zoom/arrastre, pines por categoría, búsqueda, progreso de descubrimiento y listas de verificación con porcentaje real.
- **Mejores momentos**: carrusel *Features*, buscador de vídeos, filtros/agrupación/orden, tarjetas con favorito, ficha y eliminar, copia de seguridad y estados vacíos.
- **Pulse y Crox Pro**: pestañas de juegos/ideas, ranking con Boost, recompensa diaria y racha; página Pro completa (planes mensual/anual, secciones de comparación, reseñas de ejemplo, 7 FAQ y CTA).
- **Configuración**: General, Personalización, Momentos destacados, Historial de sesiones, Accesibilidad, Mi cuenta (Perfil/Facturación/Contraseña) y Notificaciones; temas visuales, sonidos, toggles y sliders.
- **Detalles de escritorio**: ventana sin bordes, modo bandeja/arranque con Windows, atajos globales, superposición en juego, temas visuales y UI en español/inglés.
- **Novedades 1.17.0 (comunidad WeMod/Wand)**: reset/limpieza masiva de atajos, presets de mods con nombre por juego, opciones de lanzamiento CLI y `.exe` manual, semáforo automático de compatibilidad (`buildid`) + changelog/reporte copiable, toggle para ocultar mapas interactivos, escáneres GOG Galaxy y Xbox/Game Pass, autodiagnóstico de entorno (loopback/AdGuard/AV/tiendas/motor) y recuperación de ventana fuera de pantalla.

## 🎮 Motor real: RE2 Revelations 2

El motor de entrenadores no es una maqueta: en **Resident Evil Revelations 2 (Steam v5.00, x86)** Crox escribe y engancha memoria real del proceso del juego.

| Mod | Mecanismo | Estado |
|:---|:---|:---|
| Salud ilimitada · BP ilimitados · Oro ilimitado · Puntos de habilidad | Escritura de datos en memoria | ✅ Verificado |
| Sin Recargar · Matar Rápido · Objetos Ilimitados | Hooks x86 en 5 puntos del motor (Lua 5.4, timeout 3 s) | ✅ En partida · Objetos por confirmar |
| Mega XP | Bloqueado: el patrón no se pudo verificar de forma fiable | ⛔ Bloqueado en esa versión |

- **7 de 8 mods RE2** implementados en Rust (`crates/crox-process`); hooks propios, sin DLL de Wand/WeMod, sin inyección de terceros ni elusión de autenticación.
- Otros **12 juegos (392 controles)** son catálogo/memoria de mods **sin efecto en partida**: solo RE2 v5.00 x86 tiene motor activo. Los juegos x64 aún no están soportados.
- El backend local `crox_desktop` (`127.0.0.1` + `service-ports.json`) expone solo en loopback `/v3/ping`, `/api/health`, `/api/routes`, `/v3/system/probe` y `/api/account`.

## 🛠️ Compilar

Requisitos: Rust stable, toolchain GNU en Windows (`x86_64-pc-windows-gnu`) y las dependencias de `build.ps1`.

```powershell
# Release portable + recursos
powershell -NoProfile -ExecutionPolicy Bypass -File .\build.ps1 -Release
# Instalador NSIS + ZIP portátil en dist/
powershell -NoProfile -ExecutionPolicy Bypass -File .\build.ps1 -Installer
# Pruebas (46: 15 core + 8 desktop + 23 process; 3 live ignorados)
cargo test --workspace --target x86_64-pc-windows-gnu --offline
```

## ⚠️ Límites honestos

- **No es 100 % Rust puro**: el núcleo y la UI sí lo son; también hay Lua 5.4 (C vendorizado vía `mlua`), llamadas `unsafe` a APIs de Windows, instalador NSIS y una landing web en React/JSX.
- **Crox Pro, Pulse, recompensas y anuncios son demostración local**: precios/planes de referencia, sin pasarela de pago, backend social ni recompensas reales.
- **Los mapas son vectoriales propios**; no se usan teselas propietarias de Wand. Las cuentas de tienda/Steam y las descargas de mods son locales/simuladas.
- **Sin telemetría ni envío de datos** a servidores externos. El arte y los iconos de terceros pertenecen a sus autores.

## 📚 Documentación

[Arquitectura](docs/ARCHITECTURE.md) · [Motor de memoria](docs/MEMORY_ENGINE.md) · [Scripts Lua](docs/SCRIPT_ENGINE.md) · [Paridad visual](docs/VISUAL_FIDELITY.md) · [Arquitectura Wand](docs/WAND_ARCHITECTURE.md) · [Backend REA](docs/WAND_BACKEND_REA.md) · [Procedencia de datos](docs/DATA_PROVENANCE.md) · [Investigación de trainers](docs/TRAINERS_RESEARCH_1.6.md) · [Hoja de ruta WeMod](docs/WEMOD_COMMUNITY_ROADMAP.md)

<div align="center"><sub>Crox 1.17.0 · Rust + egui · Hecho para jugar sin límites. <a href="https://dreftian.github.io/Crox/">dreftian.github.io/Crox</a></sub></div>
