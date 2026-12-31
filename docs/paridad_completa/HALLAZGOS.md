# Hallazgos de la auditoría visual completa Wand 12.82.0 vs Crox 1.14.0

Fecha: 2026-12-31. Todas las capturas son `1440×825` obtenidas mediante `PrintWindow`:
- **Wand 12.82.0**: navegación real por UI Automation (`invoke` / `ExpandCollapse`) → 29 pantallas + 10 fichas de juego.
- **Crox 1.14.0**: `CROX_SKIP_SPLASH=1 CROX_WINDOW_SIZE=1440x825 CROX_QA_VIEW=<vista>` → **18/18 pares** verificados **visualmente** con `read_image`.

## Evolución medida (1.12.1 → 1.13.0 → 1.14.0)

| Pantalla | MAD 1.12.1 | MAD 1.13.0 | MAD 1.14.0 | Corr 1.13.0 | Corr 1.14.0 |
|---|---:|---:|---:|---:|---:|
| Inicio | 44.15 | 36.01 | **35.59** | 0.4695 | **0.4881** |
| Menú de perfil | 45.54 | 31.11 | **31.11** | 0.4258 | **0.4258** |
| Biblioteca | 34.79 | 33.50 | **31.09** | 0.2565 | **0.3377** |
| Mejores momentos | 35.58 | 64.94 | **51.55** | -0.0784 | **+0.1625** |
| Pulse | 41.13 | 33.65 | **33.75** | 0.2458 | **0.2463** |
| Mapas | 37.08 | 36.71 | **37.11** | 0.2576 | **0.2484** |
| Explorador de mapa (RE4) | 51.45 | 32.35 | **31.97** | 0.0678 | 0.0552 |
| Ficha RE Revelations 2 | faltante | 28.73 | **28.77** | 0.3119 | **0.3100** |
| Config: Personalización | faltante | 8.54 | **8.52** | 0.2737 | **0.2751** |
| Config: Momentos destacados | faltante | 11.01 | **10.41** | 0.1196 | **0.1767** |

## Correcciones visuales aplicadas en Crox 1.14.0 (verificadas con `read_image`)

1. **Topbar (`topbar.rs`):** corregido el texto ilegible (blanco sobre píldora clara) de `ASISTENCIA DE CROX` a gris oscuro `#1e2734`, igual que Wand.
2. **Biblioteca (`library.rs`):** corregido el **recorte de la 5.ª columna derecha** (`item_spacing.x = 0.0` dentro de `draw_grid`, evitando doble espaciado entre tarjetas) y sustituidas las portadas verticales estiradas por los **banners horizontales `460×215` (`art.row`)**. Salto de correlación de `0.2565` a **`0.3377`**.
3. **Configuración (`settings.rs`):** badge cian **`BETA`** en píldora en `Personalización` (antes texto plano `BETA ·`); `+16 px` de aire superior antes de `Momentos destacados instantáneos` (evita pegarse al título) y nota `⚠ Nota:` en `Activar pines destacados en el mapa`.
4. **Mejores momentos (`clips.rs`):** reordenado idéntico a Wand 12.82.0 (`Tus mejores momentos` → `Features` → barra de filtros → clips → `Popular en la comunidad` debajo). MAD bajó `-13.39` (`64.94 → 51.55`) y correlación subió `+0.2409` (`-0.0784 → +0.1625`).
5. **Mapas (`maps.rs`):** corregidos los badges de cantidad para coincidir con Wand (`RE Requiem 8 MAPAS`, `RE4 3 MAPAS`, `FF VII Rebirth 9 MAPAS`, `FF XVI 6 MAPAS`) y chips activos en blanco/gris claro en lugar de lima neón.
6. **Pulse (`queue.rs`):** cohete superior más grande y elevado sobre el banner morado.
7. **Ficha RE2 (`game_detail.rs`):** atribución limpia en el rail derecho (`Jugado por — (sin backend)` / `Creado por Perfil local · Crox`).
8. **QA (`app.rs`):** `CROX_QA_VIEW=map:re4` activa `map_explorer = true` para abrir directamente el explorador interactivo de RE4.

## Notas y límites honestos

- **Captura de referencia `21_mapa_explorador_re4` en Wand:** al revisarla visualmente se confirmó que Wand quedó capturado durante la pantalla de carga (fondo oscuro + logo `W` amarillo); por eso no es una comparación visual 1:1 del lienzo del mapa, aunque la captura de Crox ya muestra el explorador real operativo (438 POIs).
- **Mapas:** Crox mantiene cartografía procedural propia (no copia ni redistribuye teselas XYZ con copyright de Wand).
- **Pro:** Wand renderiza Pro dentro del shell con sidebar visible; Crox usa overlay a pantalla completa.
- **Motor RE2:** sin cambios respecto a 1.12.1 (7/8 controles habilitados en RE2 v5.00 x86; Mega XP y otros 12 juegos / 392 controles bloqueados; sin x64; RE2 no estuvo abierto durante esta ronda).
- **Privacidad:** `wand/`, `wand_uia/` y las 3 comparativas de cuenta (`16`–`18`) siguen excluidas en `.gitignore`.