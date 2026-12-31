# Hallazgos de la auditoría completa automática Wand 12.82.0 vs Crox 1.13.0

Fecha: 2026-12-31. Todas las capturas son `1440×825` obtenidas mediante `PrintWindow` (sin clics `PostMessage` frágiles):
- **Wand 12.82.0**: navegación real por UI Automation (`invoke` / `ExpandCollapse`) → 29 pantallas principales + 10 fichas de juego adicionales y volcados de árbol UIA en `wand_uia/`.
- **Crox 1.13.0**: arranque determinista por pantalla mediante `CROX_SKIP_SPLASH=1 CROX_WINDOW_SIZE=1440x825 CROX_QA_VIEW=<vista>` → **18/18 pares lado a lado** en `comparaciones/` y métricas en `metricas.json`.

> Nota honesta de observación: el modelo de esta sesión (`gemini-helium`) no declara entrada de imagen, por lo que no se inspeccionaron píxeles directamente con visión dentro del modelo; toda la verificación se apoyó en el árbol UIA vivo de Wand, métricas numéricas de imagen (`MAD`, `% píxeles >32`, correlación de luminancia) y muestreo exacto RGB por región.

## Mejoras verificadas en Crox 1.13.0 (antes vs después)

| Pantalla | MAD 1.12.1 | MAD 1.13.0 | Corr 1.12.1 | Corr 1.13.0 |
|---|---:|---:|---:|---:|
| Inicio | 44.15 | **36.01** | 0.3407 | **0.4695** |
| Menú de perfil | 45.54 | **31.11** | 0.0877 | **0.4258** |
| Biblioteca | 34.79 | **33.50** | 0.1965 | **0.2565** |
| Pulse | 41.13 | **33.65** | 0.2744 | 0.2458 |
| Explorador de mapa (RE4 vs RE4) | 51.45 | **32.35** | 0.0981 | 0.0678 |
| Ficha RE Revelations 2 | faltante | **28.73** | - | **0.3119** |
| Configuración (9 vistas completas) | faltante | **3.15–11.01** | - | 0.1154–0.3015 |

Paleta exacta medida en vivo sobre **Configuración**: Wand `(rail=#131417, main=#0d0f12, luma=21.8)` vs Crox 1.13.0 `(rail=#131417, main=#0d0f12, luma=21.7)`.

## Cambios implementados en Crox 1.13.0

1. **Configuración (`settings.rs`, `model.rs`, `app.rs`):**
   - Colores exactos de Wand 12.82.0 (`#131417` rail izquierdo, `#0d0f12` contenido, separador `#1f2228`).
   - **`Mi cuenta` desplegable** con 3 subsecciones reales: `Perfil`, `Facturación` (demo local honesta) y `Contraseña` (aviso honesto de almacenamiento local).
   - `Personalización`: atajo alternativo alineado a `Alt+W` / `Alt+\`` y nuevo slider **`Volumen de los mods` (0–100, defecto 50)**.
   - `Momentos destacados`: nuevas secciones **`Configuración de captura`** (`Calidad de vídeo` 1080p60/1080p30/720p30/360p24, `Micrófono`) y **`Nube y almacenamiento`** (preferencias locales honestas, sin nube remota).
   - `Notificaciones`: nuevos toggles `Avisos de inicio de juego`, `Alertas de juegos nuevos` y lista real `Juegos que sigues`.
   - Prueba unitaria `wand_113_settings_fields_default_on_legacy_json` en `crox-core`.
2. **Orden unificado de biblioteca (`sidebar.rs`, `home.rs`):**
   - Tanto `MIS JUEGOS` en el sidebar como la fila `Mis juegos` en Inicio usan ahora `wand_display_rank` (RE Revelations 2 primero, igual que `library.rs` y Wand 12.82.0).
   - Confirmados en vivo los **exactamente 8 juegos con pestaña Mapa** en Wand (RE Requiem, RE4, FF XVI, Spider-Man 2, RE Village, FF VII Rebirth, Mafia DE, Spider-Man MM); coincide con `MAP_GAME_IDS` en Crox.
3. **Ficha de juego (`game_detail.rs`):**
   - Panel derecho rellenado con las tarjetas reales de Wand 12.82.0: **`Vídeo`** (`Capturar clip`, `GRABAR`, duración, `Ctrl+\`, `CONFIGURACIÓN DE VÍDEO`), **`¿Se te ha ocurrido una idea?`** (`Sugerir un mod` → pestaña `Tools`), métricas `Jugado por` / `Creado por` / `Debate ↗` y el pie fijo `Elimina anuncios con Crox PRO`.
4. **Pulse (`queue.rs`):** banner morado superior a sangre con fundido inferior hacia `#14161b`.
5. **Mejores momentos (`clips.rs`):** indicadores `⌄` en los selectores de filtro/agrupación/orden y aviso de Destacados automáticos (`Ctrl+\`).
6. **QA determinista (`app.rs`):** variable de entorno opcional `CROX_QA_VIEW` (sin efecto para usuarios normales).

## Brechas y límites que siguen siendo reales (honestidad)

- **Explorador de mapas:** Wand usa teselas XYZ WebP reales servidas por `storage-cdn.wemod.com`; Crox usa cartografía procedural propia (no se copian ni redistribuyen teselas con copyright). Luminancia global muy cercana (`49.8` vs `50.6`).
- **Mejores momentos (`corr=-0.078`, `MAD=64.94`):** la distribución vertical de miniaturas brillantes difiere respecto al feed remoto en vivo de Wand (franja media brillante en Wand `89.9` vs franja inferior en Crox `88.5`).
- **Crox Pro (`MAD=60.35`):** Wand renderiza Pro como webview incrustado dentro de la ventana con sidebar visible (`#090909`, luma `51.7`), mientras Crox Pro usa overlay a pantalla completa (luma `34.7`).
- **Motor de memoria/hooks:** RE Revelations 2 no estuvo en ejecución durante esta ronda, por lo que no se repitieron pruebas en vivo contra PID real; los 3 tests `live_*` siguen ignorados por defecto y las cifras verificadas de 1.12.1 (7/8 controles RE2, Mega XP y otros 12 juegos/392 controles bloqueados, sin x64) no cambiaron.
- **Backend/servicios:** sin nube de clips, cuentas remotas, pagos, Discord Rich Presence real ni capturador OBS/FFmpeg embebido.