# Comparacion automatica Wand 12.82.0 vs Crox 1.12.1

Generado por `tools/parity_capture.py`. Cada par muestra Wand a la izquierda y Crox a la derecha.

| Pantalla | MAD (0-255) | Pixeles distintos >32 (%) | Correlacion de luminancia | Comparacion |
|---|---:|---:|---:|---|
| Inicio | 44.15 | 41.85 | 0.3407 | [abrir](comparaciones/01_inicio.jpg) |
| Menu de perfil | 45.54 | 50.77 | 0.0877 | [abrir](comparaciones/02_menu_perfil.jpg) |
| Configuracion general | - | - | - | captura faltante |
| Biblioteca | 34.79 | 31.01 | 0.1965 | [abrir](comparaciones/04_biblioteca.jpg) |
| Iniciar sin mods | 38.39 | 36.11 | 0.1787 | [abrir](comparaciones/05_biblioteca_iniciar_sin_mods.jpg) |
| Mapas | 37.08 | 38.87 | 0.2546 | [abrir](comparaciones/06_mapas.jpg) |
| Explorador de mapa | 51.45 | 60.05 | 0.0981 | [abrir](comparaciones/07_mapa_explorador.jpg) |
| Pulse | 41.13 | 47.8 | 0.2744 | [abrir](comparaciones/08_pulse.jpg) |
| Mejores momentos | 35.58 | 32.7 | 0.4953 | [abrir](comparaciones/09_mejores_momentos.jpg) |
| Ficha RE Revelations 2 | - | - | - | captura faltante |
| Hazte Pro / Crox Pro | 39.36 | 25.71 | 0.234 | [abrir](comparaciones/14_hazte_pro_overlay.jpg) |
| Pro: tarjetas | 74.55 | 72.72 | 0.1304 | [abrir](comparaciones/11_pro_wand_tarjetas.jpg) |

## Lectura honesta

- MAD y porcentaje de pixeles distintos miden diferencias de imagen, no si una UI es mejor: articulos y fondos distintos (juegos, noticias, arte) tambien cuentan.
- La correlacion de luminancia indica parecido estructural global. Debe subir al alinear jerarquia, tamanos, margenes y color de paneles.
- Las capturas de cada app estan en `wand/` y `crox/`; el estado de cada paso en `sesion.json`.

## Estado de esta ejecucion

- 10/12 pares con captura. Faltan Configuracion general, Ficha RE2 y Pro planes por limitaciones de la automatizacion de clics (ver [HALLAZGOS.md](HALLAZGOS.md)).
- Capturas Crox 05 y 11 provienen de `docs/capturas/crox-v1.8-*` (misma vista, antes de 1.12).
- El explorador de mapas compara RE4 (Wand) con RE Requiem (Crox): no es un par del mismo juego.
