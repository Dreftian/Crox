# Investigación de comunidad WeMod / Wand → Hoja de ruta de Crox

Fecha: 2027-01-01 · Fuente: `https://community.wemod.com` (Trainers, WeMod App, Support, Suggestions, General, Deals + Giveaways, PC Gaming, Horizon).

## Qué se implementó en Crox ahora

| Mejora | Origen en la comunidad | Estado en Crox |
|:---|:---|:---|
| Restablecer todos los atajos a predeterminados y limpiar todos en 1 clic | Suggestions `#378310`, `#377152` | ✅ `default_hotkey` + botones en menú `…` de ficha |
| Opciones de lanzamiento CLI por juego (`-dx12`, `-vulkan`, etc.) + editor de `.exe` manual | Suggestions `#377152`, PC Gaming `#376333` | ✅ `Game::launch_args` + `split_launch_args` + modal en ficha |
| Presets de mods con nombre por juego (guardar/aplicar/eliminar) | Suggestions `#169205` (1.233 vistas) | ✅ `ModPreset` en `Game::presets` + modal en ficha |
| Semáforo de compatibilidad automático (`Verificado`, `Solo catálogo`, `Requiere actualización`, `Retirado`, `Anti-cheat`) | Etiqueta global #4 `requires-update`, `#358922` | ✅ `Game::effective_compat_status()` compara `buildid` |
| Registro de cambios (changelog) y reporte copiable por juego | Trainers `#375136` (512 posts) | ✅ `Game::changelog` + modal Compatibilidad/Cambios |
| Toggle para ocultar mapas interactivos (`maps_enabled`) + `after_session_report` desactivado por defecto | Suggestions `#375746`, `#378360` | ✅ Settings + Sidebar + Ficha |
| Escáneres multi-tienda (GOG Galaxy y Xbox / PC Game Pass) en solo lectura | Suggestions `#376341`, PC Gaming `#376333` | ✅ `gog.rs` y `xbox.rs` integrados en `reconcile_library_state` |
| Panel de autodiagnóstico (loopback `127.0.0.1`, filtros tipo AdGuard, AV, tiendas, motor real, ventana) | WeMod App `#378279` (829 vistas), Support | ✅ `diagnostics.rs` + modal en `?`, `…` y Configuración |
| Recuperación de ventana guardada fuera de pantalla | Support `#353777` | ✅ `sanitize_saved_window_pos` en `main.rs` + persistencia `window_pos` |
| Persistencia real de `game_hotkeys_disabled` y `hide_in_sidebar` | Quality-of-life en ficha | ✅ Campos persistidos en `Game` y respetados en hotkeys/sidebar |

## Qué ya tenía Crox a su favor (y no se copió de WeMod)

- Sin límite de 2 h gratis ni anuncios de vídeo (`#376645`, `#378255`).
- Overlay sincronizado con el mismo estado en Rust (evita desync `#352145`).
- Ordenación de barra lateral (`SidebarSort`: reciente, A–Z, ranking, más mods — `#377311`).
- Multiplicadores numéricos (`ModKind::Numeric` — `#375047`).

## Pendiente honesto (fases futuras)

- **Motor de memoria x64** para los otros 12 títulos del catálogo y nuevos lanzamientos 2026 (*RE Requiem*, *Death Stranding 2*, *Crimson Desert Enhanced*, *Slay the Spire 2*, *Subnautica 2*, *Nioh 3*, *PRAGMATA*, *CONTROL Resonant*, etc.).
- **Sincronización automática de pines del mapa** (`#377220`, `#377229`) — requiere lectura de memoria o parseo de partidas guardadas por juego.
- **Descubrimiento de biblioteca no instalada** (`#378876`) sin exigir cuenta/telemetría.
- **Portabilidad Linux / Steam Deck** (`#376999`, `#376138`) — mantener `crox-core` y UI desacoplados de `windows`.
- **Completar traducciones EN y preparar más idiomas** (`#377513`).