# Recursos de Crox

Esta carpeta contiene **solo los recursos que el binario necesita en tiempo de compilación** (`include_bytes!`). No hay arte fuente crudo ni capturas de trabajo aquí.

| Ruta | Contenido | Uso |
|---|---|---|
| `embedded/` | 88 archivos, ~2.46 MB | Texturas compiladas en el ejecutable |
| `fonts/` | 6 TTF, ~1.60 MB | Tipografía embebida vía `egui::FontDefinitions` |
| `crox.ico`, `crox.png` | Icono propio | Icono de ventana e instalador NSIS |

## `embedded/`

| Patrón | Cantidad | Formato | Descripción |
|---|---|---|---|
| `<appid>.jpg` | 27 | 396×188 | Headers/cápsulas de Steam usados en las filas del inicio (13 juegos instalados + héroes/tienda + populares + recientes). |
| `icon_<appid>.jpg` | 27 | 84×84 | Iconos de la lista lateral/paleta (para los 13 juegos instalados son el icono real de 32×32 de la caché local de Steam; el resto, arte de Steam). |
| `cover_<appid>.jpg` | 13 | 112×168 | Portadas 3:4 de los 13 juegos curados (`library_600x900`; RE Requiem es un recorte de su arte oficial). |
| `hero_<appid>.jpg` | 3 | 884×496 | Héroes del carrusel (Phantom Blade Zero, Cyberpunk 2077, Dawn of War IV). |
| `detail_<appid>.jpg` | 13 | 1280×413 | Fondos inmersivos (`library_hero`) de los juegos curados. |
| `highlight_{0..3}.jpg` | 4 | 680×352 | Capturas oficiales de Steam para «Aspectos destacados populares» (RDR2, Crimson Desert, Monster Hunter Wilds, ACE COMBAT 7). |
| `logo_crox.png` | 1 | 1450×218 | Wordmark CROX propio, rasterizado desde SVG vectorial con el lenguaje de bloque/ranura de WAND. |

Los nombres/appids de filas y portadas están centralizados en `crates/crox-desktop/src/art.rs`; si se añade un juego nuevo a la biblioteca dinámica sin arte embebido, la interfaz muestra su icono real en la sidebar y un placeholder de marca en las tarjetas.

## `fonts/`

- `Inter-Regular.ttf`, `Inter-SemiBold.ttf`, `Inter-Bold.ttf`, `Inter-ExtraBold.ttf`, `Inter-Black.ttf` — familia principal de la interfaz (OFL 1.1).
- `GeneralSans-Bold.ttf` — títulos de marca (Fontshare).

`ui::install_fonts` registra las familias `FONT_UI`, `FONT_SEMI`, `FONT_BOLD`, `FONT_EXTRA`, `FONT_BLACK` y `FONT_LOGO`. No se leen fuentes del sistema para la interfaz.

## Procedencia y regeneración

El arte proviene de recursos públicos de Steam (API `appdetails`, cabeceras, cápsulas, `library_600x900`, `library_hero`, capturas de tienda) y de la caché local de Steam para los iconos de 32×32. Los scripts históricos de descarga y preparación están en [`../tools/`](../tools/README.md); trabajan sobre una carpeta temporal `assets/covers` que **no se versiona** (se eliminó tras incrustar los recursos finales). El build offline no descarga nada: usa exclusivamente esta carpeta.

Los derechos de las imágenes y logotipos de videojuegos pertenecen a sus respectivos editores; se incluyen con fines demostrativos. El logotipo CROX y los iconos vectoriales de navegación son propios.


## Crox Pro 1.4

- `pro_hero.jpg` (1500×460), `pro_overlay.jpg`, `pro_remote.jpg`, `pro_themes.jpg` (520×240): arte **original** generado proceduralmente con Pillow para la página Crox Pro. No proviene de Wand ni de terceros.
- Total tras 1.4: 92 archivos en `assets/embedded`; los 4 recursos Pro ocupan ~78 KB.


### Arte 1.6 (2026-12-28)

- `embedded/map_<appid>.jpg` (13): mapas procedurales originales 1200×600 para 2050650, 3764200, 2531310, 3378960, 287290, 2373990, 2246340, 2515020, 2651280, 1196590, 2909400, 1030840 y 1817190.
- `embedded/pulse_0.jpg`, `pulse_4.jpg`: tarjetas originales para Guildrun y Dropnauts; `pulse_1/2/3/5.jpg`: arte oficial de Steam CDN (Kingdom Hearts HD, BioShock Infinite, BioShock 2, Elden Ring Nightreign) usado como cápsula de juego.
- `embedded/pro_unlimited.jpg`, `pro_noads.jpg`, `pro_organize.jpg`, `pro_nitro.jpg`: banners originales para la página Pro ampliada.
