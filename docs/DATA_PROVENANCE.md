# Procedencia y límites de los datos — Crox 1.4.0

Este documento explica **de dónde salen** los 400 mods reales y el arte de Crox, qué se incluye, qué se dejó fuera y cómo verificarlo.

## 1. Resumen

| Dato | Origen | Incluido |
|---|---|---|
| 400 controles de mods de 13 juegos | Caché local de Wand 12.82.0 (`%APPDATA%/Wand/Local Storage/leveldb`), escrita por Wand al visitar cada juego con la sesión del usuario | Sí: metadatos en `crates/crox-core/data/trainers_real.json` |
| Catálogo y arte de juegos | API pública de la tienda Steam y arte oficial de los juegos mostrados; catálogo público de WeMod/Wand solo para consulta | Arte de los juegos mostrados en `assets/embedded` |
| Fuentes | Instalación local de Wand | `assets/fonts` (Inter OFL; General Sans según su licencia) |
| Logo CROX | Diseño propio rasterizado de SVG propio | Sí |
| Arte de Crox Pro (4 imágenes) | Generado desde cero con Pillow (script propio) | Sí: `assets/embedded/pro_*.jpg` |
| Cuenta, tokens, binarios de trainers | **No usados / no incluidos** | **No** |

## 2. Cómo se obtuvieron los trainers reales

1. Se inspeccionó la instalación local de Wand 12.82.0 (`%LOCALAPPDATA%/Wand/app-12.82.0/resources/app.asar`) para entender su arquitectura Electron/React y localizar su almacén de estado.
2. Se abrió la ventana de Wand autenticada por el usuario y se visitaron los **13 juegos instalados** con trainer: Resident Evil Requiem, Resident Evil 4, Resident Evil Village, Resident Evil Revelations 2, The Last of Us Part II Remastered, Monster Hunter Wilds, FINAL FANTASY VII REBIRTH, FINAL FANTASY XVI, Marvel’s Spider-Man 2, Marvel’s Spider-Man: Miles Morales, Lost Soul Aside, Solo Leveling: ARISE OVERDRIVE y Mafia: Definitive Edition.
3. Al abrir cada ficha, Wand descargó el trainer real y lo persistió en su almacén local Chromium (LevelDB + WAL + Snappy) bajo la clave `infinity:globalStore`. Crox leyó esos archivos en modo solo lectura con un lector propio de LevelDB/WAL para obtener el snapshot más reciente.
4. Del objeto `globalStore` se extrajeron **únicamente** `trainers[gameId]` y `gameTranslations[gameId]["es-ES"]`. **Nunca** se copiaron ni usaron las secciones de cuenta, tokens, cookies ni credenciales presentes en el mismo almacén.
5. El script de transformación (ejecutado en `%TEMP%`, fuera del runtime) generó el dataset compacto:
   - `id` = uuid del control dentro del blueprint;
   - `en` / `es` = nombre original y traducción oficial de Wand;
   - `desc_es` / `desc_en`, `instr_es` / `instr_en` = descripción e instrucciones cuando existen;
   - `cat` mapeada a las categorías de Crox: `player, weapons, enemies, inventory, physics, stats, game`;
   - `kind` normalizado: `toggle, slider, number, button, selection, incremental`;
   - `flags` (bit 0 = Tier A), `hotkeys` como códigos de teclado web, `args` de rango u opciones, `parent` para dependientes.
   - Se corrigió el mojibake de las traducciones (UTF-8 leído como Latin-1) y se comprobó que no quedaran caracteres U+FFFD.
6. **Campos excluidos a propósito**: `target` (símbolo interno de memoria del juego), `loaderArgs` (URL/hash del binario del trainer), binarios, hashes de descarga o endpoints de artefactos. Crox no descarga ni ejecuta trainers.

### Conteo por juego

| Juego | Steam AppID | GameID Wand | Mods |
|---|---:|---:|---:|
| Resident Evil Revelations 2 | 287290 | 80 | 8 |
| Mafia: Definitive Edition | 1030840 | 46363 | 7 |
| Resident Evil Village | 1196590 | 52368 | 23 |
| Marvel’s Spider-Man: Miles Morales | 1817190 | 69741 | 22 |
| Resident Evil 4 | 2050650 | 72574 | 57 |
| FINAL FANTASY XVI | 2515020 | 93380 | 26 |
| FINAL FANTASY VII REBIRTH | 2909400 | 97561 | 58 |
| Marvel’s Spider-Man 2 | 2651280 | 97720 | 22 |
| Monster Hunter Wilds | 2246340 | 98777 | 59 |
| The Last of Us Part II Remastered | 2531310 | 100078 | 31 |
| Lost Soul Aside | 3378960 | 106227 | 39 |
| Solo Leveling: ARISE OVERDRIVE | 2373990 | 106763 | 19 |
| Resident Evil Requiem | 3764200 | 114262 | 29 |
| **Total** | | | **400** |

Tipos: 246 toggle, 68 slider, 65 number, 10 button, 1 selection, 10 incremental. Categorías: 128 player, 76 inventory, 73 game, 50 weapons, 36 stats, 32 enemies, 5 physics. 156 controles tienen descripción o instrucciones.

### Honestidad sobre límites

- Los 400 mods son **metadatos y controles locales**: activan/desactivan un estado, guardan sliders y contadores y ejecutan acciones simuladas (clips/contadores). **No modifican la memoria de un juego ni aplican trucos dentro del juego.**
- La API autenticada de Wand/WeMod (`/v3/games/{id}/trainer`, `/v3/trainers/...`) respondió **403 de Cloudflare** o **401** al consultarse sin la sesión del usuario. No se intentó eludir esa protección ni se usaron tokens de la cuenta. El catálogo público `storage-cdn.wemod.com/catalog.json` sí se consultó para conocer juegos, portadas y promociones.
- Para ejecución real de los mods debe usarse la aplicación oficial Wand/WeMod con la cuenta y derechos del usuario. Crox es un catálogo/gestor local y no suplanta ese backend.
- El `cheatCount` del catálogo público puede diferir de la UI de Wand: Resident Evil Requiem tiene `cheatCount = 29` y la ficha de Wand muestra 26 mods visibles; Crox integra los 29 controles del blueprint (incluidos sliders y acciones).
- **Observación en tiempo de ejecución:** el 2026-12-28 se lanzó Resident Evil Revelations 2 desde Wand y se inspeccionó (solo lectura) la pila que carga dentro del juego. El detalle, la evidencia y los límites del experimento están en [RUNTIME_ANALYSIS_REVELATIONS2.md](RUNTIME_ANALYSIS_REVELATIONS2.md). Crox no copia ni ejecuta esos binarios; el análisis sirve de especificación para una futura implementación nativa propia.

## 3. Biblioteca dinámica

- **Steam**: lectura de `libraryfolders.vdf` y `appmanifest_*.acf`; se excluyen las herramientas 228980 y 431960. En el equipo de desarrollo había 15 juegos instalados: los 13 con trainer real + Aniimo y Dota 2 (con 5 plantillas genéricas).
- **Epic Games**: soporte para manifiestos `.item` y `LauncherInstalled.dat` con pruebas sintéticas; no se validó con una instalación real de Epic porque no había juegos de Epic en el equipo.
- Los juegos no instalados no aparecen; al desinstalar, la reconciliación los retira de la biblioteca.

## 4. Arte y marcas

- Portadas, arte de héroe, filas, iconos 32×32, arte de detalle y destacados son recursos oficiales de Steam de los juegos mostrados, usados para identificarlos en la biblioteca. No se incluye código ni arte de marca de Wand.
- El símbolo **CROX** es un diseño original. Las fuentes Inter están bajo SIL Open Font License 1.1; General Sans se usa según su licencia libre.
- Las 4 imágenes de **Crox Pro** (`pro_hero.jpg`, `pro_overlay.jpg`, `pro_remote.jpg`, `pro_themes.jpg`) se dibujaron proceduralmente con Pillow para este proyecto. La página Pro es una **demostración local**: no hay pasarela de pago ni suscripciones reales, ni arte/marca de Wand.

## 5. Landing web

`web/` contiene una landing React/JSX original con capturas reales y arte propio. El binario Rust no necesita `web/` ni Node.js para ejecutarse.

## 6. Verificación

```powershell
cargo test --workspace --target x86_64-pc-windows-gnu --offline
Get-FileHash crates\crox-core\data\trainers_real.json -Algorithm SHA256
```

Los tests de `crox-core` comprueban 13 juegos y 400 controles, tipos válidos, idempotencia del merge y conservación de mods personalizados. Ante cualquier reclamación sobre los metadatos, el mantenedor puede retirar el dataset y dejar Crox funcionando con las 5 plantillas genéricas.
