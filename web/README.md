# Crox — Landing oficial (React + JSX + Vite)

Portada estática de **Crox 1.6.0**. Presenta la app con animaciones, capturas reales y el arte original de Crox Pro. **No es necesaria para ejecutar el binario Rust.**

## Desarrollo

```powershell
cd web
npm install
npm run dev       # http://localhost:5173
```

## Build de producción

```powershell
npm run build     # genera web/dist
npm run preview   # sirve web/dist en local
```

El build usa `base: './'`, por lo que funciona en GitHub Pages y en cualquier subcarpeta. Incluye las fuentes Inter empaquetadas, imágenes optimizadas e iconos de los 13 juegos.

## Estructura

| Archivo | Contenido |
|---|---|
| `src/App.jsx` | Componentes JSX: Hero con tilt 3D, Nav sticky, Stats animadas, bento de funciones, barras de mods reales, Pro interactivo, galería con filtros y lightbox, arquitectura y descargas |
| `src/styles.css` | Sistema visual completo, animaciones, glass, responsive 1080/900/620 y `prefers-reduced-motion` |
| `src/main.jsx` | Punto de entrada React 19 |
| `public/media/` | Capturas reales de Crox 1.4, iconos y arte Pro original |
| `public/brand/` | Wordmark CROX |
| `src/fonts/` | Inter Regular/SemiBold/Bold/ExtraBold (OFL), empaquetadas por Vite |

## Secciones

1. **Hero** — «Tus juegos. Tus mods. Sin límites.» con mockup inclinado y tarjetas flotantes de búsqueda, mod real y Pro.
2. **Stats** — 400 mods reales · 13 trainers · 13 temas · 440 px–4K.
3. **Características** — biblioteca viva, motor de mods, paleta de búsqueda, Pro, configuración y responsive real.
4. **Mods reales** — reparto de los 400 controles por juego y aviso de honestidad.
5. **Crox Pro** — hero cósmico, 3 banners originales, planes demo interactivos y 6 beneficios.
6. **Galería** — capturas reales filtrables por categoría con lightbox (Esc para cerrar).
7. **Arquitectura** — 3 crates Rust, fragmento real de `real_trainers.rs` y métricas.
8. **Descargas** — enlaces directos a los artefactos de GitHub Releases.

## Despliegue

El workflow [`.github/workflows/pages.yml`](../.github/workflows/pages.yml) construye la landing y la publica en GitHub Pages al hacer push a `main`. El workflow [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) ejecuta tests Rust y build web.

## Enlaces

- Repositorio: https://github.com/Dreftian/Crox
- Instalador 1.4.0: https://github.com/Dreftian/Crox/releases/download/v1.6.0/Crox-Setup-1.6.0.exe
- ZIP portable: https://github.com/Dreftian/Crox/releases/download/v1.4.0/Crox-1.6.0-portable-win64.zip
- Landing (GitHub Pages): https://dreftian.github.io/Crox/

## Créditos

- Contenido y diseño: Dreftian.
- Fuentes: Inter (The Inter Project Authors, SIL OFL 1.1).
- Arte de juegos: © sus respectivos editores, usado para identificar la biblioteca.
- Crox es un proyecto independiente sin relación con Wand, WeMod, Steam o Epic Games.
