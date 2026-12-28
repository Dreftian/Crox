# Fidelidad visual de Crox 1.1.0 frente a Wand 12.82.0

Referencia: captura real de **Wand 12.82.0** en español, 1434×823 px, aportada por el usuario (pantalla de inicio con «Phantom Blade Zero»). Implementación: **Crox 1.1.0**, ventana nativa 1440×825 px, 100 % Rust (`eframe`/`egui`).

![Crox 1.1.0](capturas/crox-v2-home.png)

Comparativa lado a lado: [`capturas/comparacion-wand-crox.png`](capturas/comparacion-wand-crox.png).

## 1. Geometría medida (px lógicos, ventana 1440×825)

| Componente | Wand (captura 1434×823) | Crox 1.1.0 | Estado |
|---|---|---|---|
| Barra superior | 56 px, borde inferior 1 px `#696b6f` | 56 px, borde `#696b6f` | Exacto |
| Sidebar | 260 px, borde derecho `#6f7174` | 260 px, borde `#6f7174` | Exacto |
| Logotipo superior | caja (16,20)–(95,31), 80×12 | caja (16,20)–(96,31), 81×12 | ±1 px |
| Atrás / adelante | centros x≈204.5 / 236.5, y=27; atrás blanco | x=204.5 / 236.5, y=27; atrás blanco | Igual |
| Inicio + buscador | círculo 40 px + píldora 280×40, bg `#55585d` | 40 px + 280×40 centrados en grupo, bg `#55585d` | Igual |
| Iconos derecha | ayuda 32, noticias amarillo, reloj, avatar 32 | mismas posiciones relativas al borde derecho | Igual |
| Píldora Pro | 144×26, r=13, mitad azul claro + mitad blanca | 144×26, r=13, mismas mitades | Igual |
| Controles ventana | minimizar / maximizar / cerrar centrados a 119/69/19 px del borde | mismas posiciones; comandos nativos `Minimized`, `Maximized`, `Close` | Funcional |
| Filas de navegación | 5 filas, paso 36 px, icono 16–18 px, texto x=52–53 | `origin.y+9+i*36`, iconos 16–18 px, texto x=52 | ±1 px |
| Cabecera «MIS JUEGOS 13» | centro y≈273, icono libro 18×11, sort x≈221 | centro y=273, libro 17.5×11, sort x=221 | Igual |
| Lista de juegos | 13 filas, paso 32 px, icono 20×20 en x=23, texto x=52–53 | 13 filas, `row_h=32`, icono 20×20 en x=23, texto x=52 | Igual |
| Título héroe | bbox (286,86)–(509,102), 224×17 | bbox (286,86)–(505,101), 220×16 | ≈2 % |
| Flechas del héroe | círculos 28 px centrados ~x=1353/1393 (rel. 1434), chevrons y=93..100 | x=1359/1399 (rel. 1440), chevrons y=92..101 | 1–2 px |
| Tarjetas héroe | 442×248, radio 16, gap 14, x=285/741/1197, y=136..384 | 442×248, radio 16, gap 14, x=285/741/1197, y=136..384 | Exacto |
| Badges NEW/UPDATE | 18 px alto, radio 4, cian `#3ad8d9`, arriba-derecha | 18 px alto, radio 4, `#3ad8d9`, offset 18 px | Igual |
| Encabezados de sección | «Mis juegos» y≈428–442; «Más populares» 592–606; «Nuevos…» 756–770 | 427–442; 592–606; 756–770 | Exacto |
| Filas de tarjetas | 198×94, radio 10, gap 16; x=285,499,713,927,1141,1355; y=461,625,789 | mismas x, y y tamaños | Exacto |
| Scroll vertical de Inicio | sin barra visible | `ScrollArea` con barra `AlwaysHidden`; contenido inferior alcanzable | Igual |

## 2. Paleta muestreada

| Uso | Color |
|---|---|
| Fondo barra superior / línea inferior | `#1c1f25` / `#696b6f` |
| Sidebar degradado / borde derecho | `#212429 → #26282e` / `#6f7174` |
| Lienzo principal | `#1d2025` |
| Home/búsqueda | `#55585d` |
| Texto principal | blanco `#ffffff` aprox. (`#f8f9fb` en iconos) |
| Badge NEW/UPDATE | `#3ad8d9` con texto `#081c1e` |
| Insignia de trofeo | `#f6ff36` con símbolo oscuro |
| Noticias / destello del icono de ayuda | amarillo `#ffff33` / `#ffff33` |
| Botones de acento (Biblioteca, modales) | lima `#e7ff0c`, texto oscuro |

## 3. Tipografía

Wand incluye en `app.asar` las fuentes open source **Inter** (Regular, SemiBold, Bold, ExtraBold, Black…), **General Sans** y **Artex** (subconjunto), además de Material Symbols Rounded. Se extrajeron los WOFF2, se convirtieron a TTF con `fontTools` + `brotli` y Crox embebe las variantes usadas de Inter y General Sans:

- Logotipo `CROX`: Inter Black 17 px con tracking 10.4 px (recreación del wordmark ancho de Wand; la marca cambia a CROX).
- Título del héroe: Inter ExtraBold 22.7 px.
- Encabezados de sección: Inter Bold 15.5 px.
- Navegación lateral: Inter Bold 15.4 px. Cabecera «MIS JUEGOS»: Inter Bold 11.1 px + contador Inter SemiBold 10.8 px.
- Lista de juegos: Inter SemiBold 13.75 px (renderizado efectivo 14 px), ancho máximo 190–190.5 px con elipsis. Se reproduce el truncado exacto de la captura: `Rem…`, `OVE…`, `REBIR…`, `Mile…`.
- Textos de búsqueda, modales y resto de vistas: Inter Regular/SemiBold/Bold heredados por `install_fonts()`.

La rasterización de `egui` difiere ligeramente de Chromium: los textos miden ~4 % más de ancho que la captura original (p. ej. «Resident Evil 4» 99 px frente a 95 px). Por eso el umbral de elipsis se ajustó por título en la lista curada.

## 4. Recursos gráficos

- **27 filas**: headers oficiales de Steam (460×215) reducidos a 396×188 (2× de 198×94). Para Palworld y Diplomacy is Not an Option se recortó su cápsula 616×353 porque su header actual lleva bandas de actualización que no aparecen en la captura. Todos los títulos visibles de «Mis juegos» y «Más populares» (salvo la sexta tarjeta parcial) usan el mismo header oficial que se ve en Wand.
- **3 héroes (884×496)**:
  - *Phantom Blade Zero*: captura oficial de Steam `shots_4115450/6.jpg` (puente lluvioso) + título serif espaciado «PHANTOM BLADE ZERO» compuesto con Georgia. La captura original de Wand muestra otra escena blanca; se eligió la captura oficial más cercana en paleta y composición.
  - *Cyberpunk 2077*: captura oficial `shots_1091500/15.jpg` (la misma calle nocturna con rótulo TURBO) + logotipo oficial transparente `1091500_logo.png` descargado del CDN de Steam, con sombra suave. Coincide prácticamente con la tarjeta de la captura.
  - *Warhammer 40,000: Dawn of War IV*: cápsula oficial `capsule_616x353.jpg` con el marine rojo, el logo y la esfera incandescente; muy cercana a la tarjeta original.
- **Iconos de la lista**: se descubrió que Wand usa los iconos cuadrados de 32×32 de la caché local de Steam (`appcache\librarycache\<appid>\<hash>.jpg`). Se copiaron los 13 de los juegos instalados a `assets/covers/steam_icons` y se reescalaron a 84×84; coinciden con los de la captura (Leon, «LSA», «XVI», araña de Spider-Man, etc.).
- **Iconos de navegación**: dibujados vectorialmente con `egui::Painter` (mapa plegado, tarjetas apiladas con play, rayo, rejilla 2×2, llama, libro abierto, regalo, flechas de orden). Son aproximaciones vectoriales, no SVG extraídos de Wand.
- Todo el arte final está en `assets/embedded/` (1.1 MB, 57 archivos) y se incrusta con `include_bytes!`; el ejecutable funciona sin red y sin carpeta de recursos externa. Las fuentes originales de descarga quedan en `assets/covers/` y los scripts reproducibles en `tools/`.

## 5. Diferencias conocidas (honestidad visual)

1. **Marca**: dice CROX / Crox Pro en lugar de WAND / Wand Pro. La píldora mantiene literalmente «ASISTENCIA DEMO» y «HAZTE PRO» como en la captura.
2. **Héroes 1 y 3**: son arte oficial actual de los mismos juegos, no el fotograma exacto de Wand. El héroe 2 sí usa la misma escena y logotipo oficial.
3. **Sexta tarjeta de «Más populares»** (solo 79 px visibles): la captura parece un arte blanco; Crox usa el header azul de ELDEN RING NIGHTREIGN. El resto de las tarjetas visibles coincide con los juegos y headers de la captura.
4. **Tercera fila**: la primera tarjeta usa Infinity Nikki (rosa pastel) porque en la captura solo se ve una franja de 34 px; las demás son Diplomacy is Not an Option, Slime Rancher 2, Galaxy Unwritten, Car For Sale Simulator y The Outlast Trials.
5. **Tipografía**: mismo diseño Inter, pero rasterizado nativo de egui; pequeñas diferencias de 1–4 px en anchos y bordes.
6. **Ventana**: 1440×825 (geometría que Wand declara en su código) frente a los 1434×823 de la captura; los elementos anclados a la derecha se desplazan los 6 px de diferencia.
7. **Otras vistas** (Biblioteca, Mapas, Capturas, Cola, detalle de juego, Ajustes…): conservan su diseño funcional anterior, ahora con la nueva barra superior, sidebar, tipografía Inter y paleta. No existen capturas de referencia de todas ellas para una réplica pixel a pixel.

## 6. Interacciones verificadas en Crox 1.1.0

- Navegación lateral: Mapas, Mejores momentos, Crox Pro, Biblioteca, Pulse y los 13 juegos.
- Flechas atrás/adelante del topbar e icono Inicio.
- Buscador: foco, pegado/escritura, filtro de Biblioteca y restauración del placeholder.
- Modal Crox Pro: apertura y cierre. Modal de juego de tienda: apertura desde tarjeta no instalada y cierre.
- Carrusel: flecha siguiente/anterior, desplazamiento de la tarjeta activa al borde izquierdo, título sincronizado, ciclo con la última tarjeta y sincronización tras maximizar.
- Scroll vertical de Inicio (ratón) con la tercera fila completamente accesible.
- Botón maximizar: cambia a 2560×1408 y adapta el layout; el mismo botón restaura.

## 7. Cómo regenerar el arte

```powershell
python tools\fetch_steam_art.py      # descarga headers/cápsulas oficiales a assets/covers
python tools\build_art.py            # genera assets/embedded/{appid}.jpg
python tools\process_hero_art.py     # héroes 884×496 e iconos 84×84 (requiere Pillow)
```

En esta máquina se usó el Python portable del entorno con Pillow; los scripts son idempotentes y documentan las URLs de Steam utilizadas.

## 8. Actualización Crox 1.2.0 — vistas completas y fidelidad

La captura de Inicio de 1.1 se conserva como referencia geométrica. Crox 1.2.0 mantiene esas medidas (topbar 56 px, sidebar 260 px, carrusel 442×248, tarjetas 198×94, Inter embebida) y añade las vistas que faltaban respecto a las capturas reales de Wand 12.82:

- **Logotipo CROX (1.2)**: wordmark vectorial propio de 725×109 con el mismo sistema de letras bloque/ranuras que WAND; se pinta a 80×12 px en la topbar. Ver [`capturas/crox-v1.2-home.png`](capturas/crox-v1.2-home.png).
- **Menú de perfil**: panel flotante gris translúcido de 290×352 px anclado a la derecha de la topbar (screen.right()-42, y=60), con avatar, Mi perfil, Ayuda, Conectar a Steam, Discord, Recompensas, Compartir comentarios y Configuración. Captura: [`capturas/crox-v1.2-menu-perfil.png`](capturas/crox-v1.2-menu-perfil.png).
- **Configuración**: overlay casi a pantalla completa (margen 20 px, radio 18, fondo `#12151b`), sidebar interna de 7 secciones, títulos grandes (32 px ExtraBold), filas con descripción y control a la derecha, interruptores segmentados OFF/ON cian, combos, paletas de 13 temas, botón de versión v1.2.0 y scroll propio. Capturas: `crox-v1.2-configuracion-general.png`, `crox-v1.2-configuracion-personalizacion.png`, `crox-v1.2-configuracion-notificaciones.png`.
- **Ficha de juego**: fondo artwork oficial con gradientes (sin moiré), topbar/sidebar translúcidas, sidebar contextual (juego + play, Personalizar, Mapa/Mejores momentos/Sugerencias con badge NUEVO, nav estándar y lista activa), portada 3:4 de 56×80, título 26 px ExtraBold, botón Jugar blanco con dropdown, estrella/campana, Mods guardados + PRO, Ayuda y «…»; paneles translúcidos de mods (grupos plegables, OFF/ON, atajos F1–F5, stepper, Aplicar) y panel derecho con minimapa pixel-art y Resumen de sesión. Captura: [`capturas/crox-v1.2-ficha-juego.png`](capturas/crox-v1.2-ficha-juego.png).
- **Pestañas contextuales**: Mapa (mapa pixel-art + marcadores sugeridos/guardados + Abrir mapa interactivo), Mejores momentos (clips del juego), Sugerencias (4 tarjetas de acciones) y Sesiones (historial). Captura del Mapa: [`capturas/crox-v1.2-mapa-juego.png`](capturas/crox-v1.2-mapa-juego.png).
- **Movimiento y scroll**: carrusel con título sincronizado al primer elemento visible, hover en tarjetas, toasts legibles anclados abajo a la derecha por encima de overlays, scroll vertical de Inicio sin barra visible, scroll horizontal por arrastre en filas y scroll propio en Configuración y ficha.

Diferencia conocida: el arte de héroe 1 (Phantom Blade Zero) usa una captura oficial en niebla con el título superpuesto y el héroe 2 una captura nocturna oficial de Cyberpunk con su logotipo; no son fotogramas idénticos a los de Wand. El sexto juego parcial de «Más populares» es ELDEN RING NIGHTREIGN. Los juegos detectados fuera de los 13 curados (Aniimo, Dota 2) muestran icono real de Steam y placeholder de marca en «Mis juegos».

## 9. Actualización Crox 1.3.0 — auditoría en vivo con Wand 12.82.0, responsive y movimiento

La comparación se hizo con **ambas aplicaciones abiertas a la vez** (Wand 12.82.0, 1442×826; Crox 1440×825) mediante capturas de ventana. Las comparativas están en [`capturas/`](capturas/):

- `comparativa-wand-crox-inicio.png`: inicio real de Wand (héroe Dawn of War IV, Subnautica 2, Crimson Desert; «Mis juegos» 13 títulos) frente al inicio de Crox 1.3.0.
- `comparativa-wand-crox-inicio-inferior.png`: secciones bajas del inicio de Wand (tiles promocionales, «Aspectos destacados populares», «Colecciones de juegos») frente a Crox.
- `comparativa-wand-crox-busqueda.png`: paleta de búsqueda superpuesta de Wand (lupa + «Usa ↑ ↓ para navegar» + Partidas recientes + Mis juegos) frente a la nueva paleta de Crox.
- `comparativa-wand-crox-ficha.png`: ficha de Resident Evil Requiem en Wand (26 mods, mapa Wrenwood, panel de anuncio) frente a Crox (5 mods base, minimapa y Resumen de sesión).
- `comparativa-wand-crox-configuracion.png`: Configuración General a pantalla completa de Wand frente a Crox 1.3.0 (rail 308 px, columna 710 px, toggles cian, footer v1.3.0).

### Geometría y comportamiento observados en Wand en vivo

- **Topbar**: 56 px, logo, atrás/adelante, casa+Buscar centrados, ayuda/novedades/reloj/avatar, píldora «ASISTENCIA DEMWAND / HAZTE PRO» y controles de ventana. En Crox la píldora es «ASISTENCIA DEMO / HAZTE PRO»; a partir de 1080 px se conserva completa, por debajo se simplifica a avatar + controles y a <600 px se ocultan flechas.
- **Paleta de búsqueda**: panel oscuro #1b1e23 de ~624 px, radio 16, cabecera con lupa grande, texto «Buscar», indicación de teclado a la derecha; filas con icono 28 px y títulos bold. Crox usa 630 px máx., ancho `(width-32).clamp(318,630)`, fondo #1b1e23, slide 0.14 s, búsqueda en vivo y navegación ↑↓/Enter/Esc/clic.
- **Inicio extendido**: fila de 6 tiles 195×70, «Aspectos destacados populares» con tarjetas 16:9 (~340×176) y botón play de 34 px, pie título + `#Game event`; «Colecciones de juegos» con 10 tiles oscuros en 3 columnas. Crox replica las tres secciones con arte oficial de Steam (4 capturas de destacados de 680×352 en `assets/embedded/highlight_*.jpg`) y acciones reales en cada colección.
- **Configuración fullscreen**: X a `right-34, top+52`; rail con x inicial 38, filas de 36 px (texto 15 px); contenido desde x≈322 con ancho máximo ≈710; footer «Buscar actualizaciones» + versión. Crox 1.3.0 usa exactamente esas métricas en escritorio. A <980 px el rail pasa a chips desplazables y las filas reorganizan controles; a <560 px las descripciones se acortan y los controles se estrechan (168 px) sin solapes.
- **Controles nuevos de Configuración** (paridad con Wand live):
  - Personalización: Desactivar atajos, BETA nueva superposición, BETA tecla alternativa Alt+O/Alt+`, Desactivar entrada de voz, tecla de voz Alt V, Desactivar Guía del juego, Desactivar mods anclados automáticamente, Sonidos de los mods.
  - Momentos destacados: «Momentos destacados instantáneos», duración por radios 15/30/60/120 s, atajo Ctrl+\, pines destacados con aviso, «Destacados automáticos» y activación de eventos.
  - Historial de sesiones: «Procesar sesiones de juego», retención y limpieza.
  - Accesibilidad: tema de contraste de Windows, Punto de enfoque, Estilo Punto/Punto de mira/Cuadrícula, slider Tamaño 4–32, Color Verde claro/Blanco/Amarillo, slider Opacidad 10–100 %, Reducir movimiento, Texto grande 115 %.
- **Ficha de juego en vivo**: Wand mostró estrella en contorno (no rellena), badges PRO con degradado cian→violeta, 26 mods remotos y panel de anuncio bajo el minimapa. Crox cambió la estrella a contorno por defecto, añadió el degradado PRO y mantiene «Resumen de sesión» (sin anuncios).

### Matriz responsive verificada en Crox 1.3.0

| Tamaño | Sidebar | Topbar | Inicio observado | Ficha / Configuración |
|---|---|---|---|---|
| 1600×900 | 260 completa | completa | 3 héroes completos, 6 cards por fila | 2 columnas / rail 308 + 710 |
| 1440×825 | 260 completa | completa | 3 héroes (3.º parcial), 5 cards + parcial | 2 columnas / rail 308 + 710 |
| 1280×800 | 224 medium | avatar + controles | 2 héroes + parcial, 4 cards + parcial; nav sin truncar tras corregir ancho de etiqueta | 2 columnas si cabe / columna adaptable |
| 1024×700 | 76 rail | compacta | 2 héroes + parcial, rail de iconos con scroll | compacta (chips) |
| 820×680 | 76 rail | compacta | 2 héroes, 3 cards + parcial | compacta |
| 640×640 | 76 rail | compacta (sin flechas) | 1 héroe grande, 2 cards (2.ª parcial) | compacta |
| 480×640 | 76 rail | logo + inicio + Buscar + avatar + controles | 1 héroe, 2 cards, sin solapes | ficha 1 columna con mods operativos; Configuración con chips + filas apiladas (General, Personalización, Accesibilidad, Cuenta, Notificaciones verificadas) |

### Animaciones y efectos 1.3.0

- Carrusel: ease-out cúbico 0.26 s; el título sigue la tarjeta activa; arrastre/rueda y flechas compatibles con ancho fluido.
- Cambio de ruta: fundido de 0.20 s; paleta de búsqueda: slide 0.14 s; hover/active en tarjetas, botones y rail.
- `animations_enabled` y `reduce_motion` desactivan el movimiento no esencial; `large_text` (115 %) y foco de accesibilidad siguen activos.

### Diferencias honestas que permanecen en 1.3.0

- El inicio de Wand es un feed online (héroes y eventos cambian: en la auditoría mostró Dawn of War IV / Subnautica 2 / Crimson Desert); Crox usa curaduría local fija con arte oficial de Steam.
- Wand tiene backend remoto de cuentas, 26 mods reales para RE Requiem y anuncios; Crox tiene 5 mods base por juego + mods personalizados, sin backend remoto ni inyección ni anuncios.
- El arte de destacados y héroes no es idéntico fotograma a fotograma; el sexto juego parcial de «Más populares» es ELDEN RING NIGHTREIGN. Crox muestra 15 juegos instalados reales (incluye Aniimo y Dota 2) frente a 13 compatibles en Wand.
- La iconografía de Crox es vectorial propia y la marca es CROX; no se reutiliza el logotipo ni los iconos patentados de Wand.


---

## 10. Crox 1.4.0 — mods reales, Pro y landing

- **Ficha de juego con mods reales**: para Resident Evil Requiem, Crox muestra ahora «Buscar entre 29 mods» y los controles reales del trainer (antes 5 plantillas): Modo Dios/Ignorar Golpes (Num1), Salud ilimitada (Num2), Multiplicador de Defensa (slider/stepper 0.0, Shift+F1), Munición ilimitada, Sin recarga, Recarga Instantánea, Superprecisión, Sin retroceso, Fuego rápido, Granadas/Arrojes ilimitados, La Durabilidad del Arma No Disminuirá; Enemigos 2 con Superdaño/Matar de un solo disparo y Multiplicador de daños. Wand 12.82 en vivo muestra 26 mods visibles y un anuncio en la columna derecha; Crox integra los 29 controles del blueprint y mantiene «Resumen de sesión» sin anuncios.
- **Comparativa**: [docs/comparativas/comparativa-wand-crox-mods-1.4.png](comparativas/comparativa-wand-crox-mods-1.4.png).
- **Crox Pro original**: en lugar de replicar la página Wand Pro (astronauta/caballero translúcidos, marca WAND PRO), Crox 1.4 estrena una página fullscreen propia con hero cósmico de cubo de cristal (arte generado con Pillow), título «HAZ QUE TUS JUEGOS SEAN MÁS ÉPICOS», 3 planes de demostración en tarjetas, 3 banners de funciones, 6 beneficios, footer legal y estado persistente. La comparativa lado a lado está en [docs/comparativas/comparativa-wand-crox-pro-1.4.png](comparativas/comparativa-wand-crox-pro-1.4.png).
- **Estados Pro verificados**: inactivo (HAZTE PRO), activo Mensual (borde cian, botón «Plan activo ✓», chip PRO ACTIVO · Mensual, toast «Plan Mensual activo (demo local, +5 Boosts).»), cambio de plan (Cambiar a este plan), «Probar 7 días gratis» (trial) y «Desactivar demostración Pro». El saldo de Boosts pasa de 5 a 10 solo en la primera activación.
- **Responsive Pro**: a 480×640 el hero compacto muestra «HAZ QUE TUS JUEGOS BRILLEN MÁS», planes en columna y artículos apilados; etiquetas legales con ajuste de línea; sin recortes.
- **Ficha compacta con datos reales**: a 480×640 Lost Soul Aside muestra «Jugador 17», toggles OFF/ON, steppers de edición (Shift+F1…), pills de atajo y el botón «+ Mod»; las etiquetas largas se truncan con puntos suspensivos.
- **Límites honestos**: los 400 mods son metadatos/controles locales sin ejecución dentro del juego; el arte Pro es original y no usa marca Wand; los precios de los planes son de demostración local.

## 11. Landing web (React + JSX)

- Portada en `web/` con las secciones Hero, Stats, Características, 400 mods reales, Crox Pro, Galería, Arquitectura y Descargas. Usa capturas reales de la release 1.4.0 servidas en `web/public/media` y 4 banners Pro originales.
- Animaciones: tilt 3D del mockup, auroras, grain, contadores con IntersectionObserver, reveals progresivos, marquee de juegos, filtros de galería y lightbox con Esc; respeta `prefers-reduced-motion`.
- Verificada con 65 imágenes cargadas sin errores, 10.635 px de alto en 1280×800, selección de plan interactiva y filtro Inicio (2 capturas). Capturas: `docs/capturas/web-crox-1.4-hero.png` y `docs/capturas/web-crox-1.4-pro.png`.


## 12. Crox 1.6.0 — splash, Maps, Mejores momentos, Pulse y Pro ampliado (2026-12-28)

- Splash original con auroras, partículas, spinner y lema; sin marca Wand.
- Mapas: galería de 15 juegos con arte cartográfico original (13 imágenes embebidas), filtros y orden; explorador RE4 con 438 pines procedurales, progreso de descubrimiento, checklist por categorías, búsqueda, zoom/arrastre, pines propios persistentes.
- Mejores momentos: comunidad de ejemplo (4 tarjetas con arte oficial de Steam), funciones de captura, filtros/agrupación, vista previa modal y backup JSON real en `%APPDATA%\Crox\backups\clips-backup.json`.
- Pulse: hero degradado con cohete propio, podio con arte de Steam/CDN y tarjetas propias para Guildrun/Dropnauts, Boosts votables persistentes, recompensa diaria local, racha e invitación.
- Pro: 9 tarjetas ilustradas (13 imágenes originales en total con las 4 iniciales), 8 beneficios, 3 planes demo. Todo lo no implementado (backend social, cuentas, pagos, Nitro) está etiquetado como demo o referencia.
- Capturas release: `docs/capturas/crox-v1.6-*.png`. Investigación de trainers: `docs/TRAINERS_RESEARCH_1.6.md`.
