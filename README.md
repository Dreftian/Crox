# Crox 1.15.0

**Tus juegos. Tus mods. Sin límites.**  
Aplicación de escritorio nativa para Windows escrita en **Rust** (egui/eframe), con una landing web en **React + JSX** y una página **Crox Pro** original. Inspirada en la experiencia de usuario de Wand 12.82.0, sin Electron ni dependencias de su backend.

[![Release](https://img.shields.io/badge/release-v1.15.0-39d8d9)](https://github.com/Dreftian/Crox/releases/tag/v1.15.0)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B%20%7C%20Windows%20x64-ea5b1c)](https://github.com/Dreftian/Crox)
[![Tests](https://img.shields.io/badge/tests-38%20passing-34d399)](https://github.com/Dreftian/Crox/actions)
[![License](https://img.shields.io/badge/license-MIT-7c5cff)](LICENSE)

- **Repositorio:** https://github.com/Dreftian/Crox
- **Landing (GitHub Pages):** https://dreftian.github.io/Crox/
- **Instalador:** [Crox-Setup-1.15.0.exe](https://github.com/Dreftian/Crox/releases/download/v1.15.0/Crox-Setup-1.15.0.exe) — tamaños y SHA-256 exactos en la página de la release
- **ZIP portable:** [Crox-1.15.0-portable-win64.zip](https://github.com/Dreftian/Crox/releases/download/v1.15.0/Crox-1.15.0-portable-win64.zip)

> ### Estado real del motor en Crox 1.15.0 (leer primero)
> Crox tiene un motor nativo en Rust con escrituras verificadas, hooks inline x86 propios y Lua 5.4 embebido. En **Resident Evil Revelations 2 (Steam v5.00, x86)** hay **7 de 8 controles habilitados**:
> - **Datos congelados/verificados en memoria (4):** Salud ilimitada (`jjd84fso`; prueba de 540→1000 y reposición tras daño), BP ilimitados (`btiie89b`, 9.999.999), Oro ilimitado (`9qhqe2ql`, 9.999.999) y **Puntos de Habilidad ilimitados (`7huorm9n`, pRaidBase+0xC1D8: 20→9.999.999 en la sesión real; antes usaba un hook de lectura que no funcionaba)**.
> - **Hooks inline x86 propios (5 sitios para 3 mods):** Sin Recargar (`9qtu0axl`, **RVA 0x313585**, retorno normal de la función de gasto de munición llamada desde 0x714fc0; confirmado en partida por el usuario), Matar Rápido (`l79xdb9y`, RVA 0x42AFD3, daño 100.000; confirmado en partida) y **Objetos ilimitados (`7ce0se0e`) con tres hooks**: lectura de objeto al usarlo (`itemReadOnUse-c`, RVA 0x5951AA, 5 B; hierbas, torniquetes, desinfectante, bolsa de munición y subarmas), uso de habilidades (`skillChkZeroOnUse`, RVA 0x2DEF3F, 6 B) y lanzamiento de subarma (`subWeaponWriteOnThrow`, RVA 0x3152C8, 5 B). Los dos últimos se añadieron en 1.12.1 a partir de los scripts públicos Inf. Herb / Inf. Sub-Weapon / Skill de la misma tabla; el conjunto se instala en bloque y se deshace completo si una receta falla. El efecto de Sin Recargar y Objetos ilimitados sigue pendiente de confirmación en una partida cargada; si algo no responde como esperas, abre el icono amarillo «i» para ver exactamente qué cambia.
> - **Sigue bloqueado (1):** Mega XP (no hay perfil verificado). **Los otros 12 juegos con trainer (392 controles) son solo metadatos**: la UI rechaza activarlos.
> - **Icono amarillo de información:** aparece en los mods que traen explicación (como en Wand; en RE Revelations 2 ninguno la trae, así que no se muestra). Cuando está presente, pulsa el círculo `i` para abrir una tarjeta con qué hace, su estado, atajo, rango/paso si es numérico y si el motor lo admite en tu versión.
>
> Crox **no usa DLL empaquetadas de Wand/WeMod, no elude autenticación ni pagos y no inyecta una DLL en el juego**. Crox Pro es una demostración local sin cobros. La consola Lua está integrada (perfil → Scripts Lua) y limita cada ejecución a 3 s.

## Novedades de Crox 1.15.0 — Backend local y servidor REST propio (REA de Wand 12.82.0)
- **Investigación REA completa:** [`docs/WAND_BACKEND_REA.md`](docs/WAND_BACKEND_REA.md) documenta `WandAuxiliaryService.exe` (764 tipos, 5.190 métodos), `GameLauncher.exe`, 261 constantes IPC `ACTION_*/EVENT_*`, `service-ports.json` (`wand_desktop`), `127.0.0.1:4318` (OTLP), `127.0.0.1:9091/ws` y ~60 rutas `/v3/...` (sin tocar credenciales ni servidores remotos).
- **Daemon local `crox_desktop` (`local_backend.rs`):** arranca automáticamente en `127.0.0.1:0` (solo loopback), publica `%APPDATA%\Crox\service-ports.json` con el mismo esquema de descubrimiento que Wand (y lo limpia al cerrar) y sirve **20 rutas REST/JSON reales** (`/v3/ping`, `/api/routes`, `/v3/system/probe`, `/v3/account`, `/v3/account/followed_games`, `/v3/games`, `/v3/games/:id/trainer`, `/v3/game-sessions`, `/v3/user/videos`, `/v3/boost`, `/v3/game_maps`, `/v3/features`, `/v3/notification-feed`, `/v3/runtime/status`) más un **sink OTLP local** (`POST /v1/{traces,metrics,logs}` en memoria, sin salida externa).
- **Sonda de hardware y AV (`crox-process::sysprobe`):** RAM, CPU, núcleos, tamaño de página, uptime (`GetSystemInfo`/`GetTickCount64`/`GlobalMemoryStatusEx`) y antivirus instalados vía `SecurityCenter2` en segundo plano.
- **Panel en vivo (`ui/architecture.rs`):** muestra puerto, PID, `service-ports.json`, `HardwareProbe`, contadores OTLP, tabla actualizada Wand 12.82.0 vs Crox 1.15.0 y catálogo completo de rutas REST.
- **Pruebas:** **38/38 tests automáticos pasan** (13 core + 18 process + 7 desktop, incluidos `hardware_probe_reports_sane_host_metrics` y `local_backend_serves_routes_otlp_and_cleans_registry`), 3 `live_*` ignorados, 0 warnings.

## Novedades de Crox 1.14.0 — auditoría visual directa con `read_image`
- **Correcciones detectadas sobre los píxeles reales:** texto oscuro legible en la píldora `ASISTENCIA DE CROX` de la barra superior; **Biblioteca** sin recorte en la 5.ª columna y usando banners `460×215` sin estirar (`corr 0.2565 → 0.3377`, `MAD 33.50 → 31.09`); badge cian **`BETA`** en `Configuración → Personalización` y espaciado superior + nota `⚠` en `Momentos destacados`; **Mejores momentos** reordenado como Wand (`Popular en la comunidad` debajo, `MAD 64.94 → 51.55`, `corr -0.0784 → +0.1625`); **Mapas** con conteos reales (`RE Requiem 8`, `RE4 3`, `FF VII Rebirth 9`, `FF XVI 6`) y chips blanco/gris; cohete más grande en **Pulse**; atribución limpia en **Ficha RE2**; `CROX_QA_VIEW=map:re4` abre directamente el explorador.
- **Verificación:** **36/36 tests automáticos pasan**, 3 `live_*` ignorados, 0 warnings. Informe actualizado en [`docs/paridad_completa/HALLAZGOS.md`](docs/paridad_completa/HALLAZGOS.md).

## Novedades de Crox 1.13.0 — auditoría completa Wand 12.82.0 (18/18 pares)
- **Auditoría automatizada completa:** capturas `1440×825` de Wand 12.82.0 navegadas por UI Automation (29 pantallas + 10 fichas de juego) y 18/18 pares lado a lado con Crox mediante `CROX_QA_VIEW` + `PrintWindow`. Informe y métricas en [`docs/paridad_completa/README.md`](docs/paridad_completa/README.md) y [`HALLAZGOS.md`](docs/paridad_completa/HALLAZGOS.md).
- **Configuración exacta:** paleta medida de Wand (`#131417` rail / `#0d0f12` contenido), `Mi cuenta` desplegable (`Perfil`, `Facturación`, `Contraseña`), atajo `Alt+W`, slider `Volumen de los mods` (0–100), secciones `Configuración de captura` y `Nube y almacenamiento` (preferencias locales honestas), y en `Notificaciones` los avisos de inicio/nuevos juegos y lista real `Juegos que sigues`.
- **Orden unificado:** `MIS JUEGOS` en Inicio y Sidebar comparten `wand_display_rank` con Biblioteca (RE Revelations 2 primero). Confirmados los 8 juegos con pestaña Mapa en Wand.
- **Ficha de juego, Pulse y Momentos:** rail derecho de la ficha con tarjetas `Vídeo` (`GRABAR`, `CONFIGURACIÓN DE VÍDEO`), `¿Se te ha ocurrido una idea?` (`Sugerir un mod`) y créditos; banner morado a sangre en Pulse; selectores `⌄` y aviso de Destacados automáticos en Mejores momentos.
- **Pruebas:** **36/36 tests automáticos pasan** (13 core + 17 process + 6 desktop), 3 `live_*` ignorados (RE2 no estaba abierto en esta ronda), 0 avisos.
- **Límites vigentes:** mapas sin teselas con copyright de Wand, sin backend nube/pagos/OBS, Mega XP y otros 12 juegos (392 controles) bloqueados, sin x64.

## Novedades de Crox 1.12.1 — Objetos ilimitados cubre también habilidades y subarmas
- **Tres hooks para un mismo mod:** `7ce0se0e` ahora instala `itemReadOnUse-c` (RVA 0x5951AA), `skillChkZeroOnUse` (RVA 0x2DEF3F; mantiene al menos 2 usos si la habilidad no es infinita -1) y `subWeaponWriteOnThrow` (RVA 0x3152C8; garantiza 1 carga al lanzar una subarma). Antes solo se parcheaba el primero, por lo que subarmas y habilidades podían agotarse aunque los objetos de curación no.
- **Instalación transaccional y rollback múltiple:** si falla la segunda o tercera receta, las ya instaladas se restauran y liberan; al desactivar se restauran los tres sitios en orden inverso. La sonda de `probe_process` revisa todos los sitios del mod.
- **Validado en vivo (RE2 Steam v5.00, PID 25304):** `live_hooks` instaló los 3 hooks de Objetos ilimitados (`RVA 0x5951AA, 0x2DEF3F, 0x3152C8`), los desactivó y comprobó que el proceso seguía Responding=True con 67 hilos; inspección independiente de memoria confirmó los bytes originales restaurados en los tres sitios. **35 tests automáticos pasan** (12 core + 17 process + 6 desktop), 3 live manuales ignorados, 0 avisos. El efecto en partida de habilidades/subarmas queda pendiente de que el usuario lo pruebe; Mega XP (8.º mod) y los otros 12 juegos siguen bloqueados.

## Novedades de Crox 1.12.0 — ficha de juego alineada con Wand
- **Barra lateral contextual:** ancho 268 px, tarjeta de juego gris con icono 24, «Mapa» solo en los 8 juegos con mapas, elementos Más/Menos reubicados, sin barras verdes ni scrollbar visibles, altura y espaciado como Wand.
- **Cabecera y controles:** portada 58×80, título 26, botón Jugar partido 168×40, controles derechos agrupados (estrella+campana, Mods guardados, Ayuda, menú), búsqueda centrada y filtro circular; se eliminó el botón amarillo «+ Mod» y los acentos amarillos de la lista.
- **Lista de mods:** grupo «Fijados» con duplicados por categoría, ids únicos, cabeceras sin contador, filas de 44 px, toggles oscuros con OFF visible, atajos más pequeños alineados, pines rellenos siempre visibles y el punto amarillo «i» reservado a mods con explicación.
- **Panel derecho:** «Guía de Crox» con anillo/controles y pie «Elimina anuncios con Crox PRO» visible al pie de la ventana, en lugar del resumen y minimapa anteriores.

## Novedades de Crox 1.12.0 — recuperación de parches huérfanos verificada en vivo
- **Corregido un fallo real en la recuperación:** al recuperar un parche Crox antiguo (salto E9 huérfano de una instancia que murió sin limpiar), `hooks::install` restauraba los bytes del juego para instalar el stub nuevo, pero guardaba como `original` los bytes E9 viejos; al desactivar el mod volvía a escribir aquel salto. Ahora el rollback usa los bytes originales verificados de la receta. Así, tras recuperar un parche huérfano, desactivar el mod deja el sitio exactamente como el juego original.
- **Validado en vivo contra RE Revelations 2 PID 548 (Steam v5.00 x86):** la nueva prueba manual `live_stale_patch` instala Matar Rápido, abandona el runtime sin Drop (`mem::forget`) para simular un cierre abrupto de Crox, comprueba que la sonda detecta «parche Crox previo», conecta una segunda sesión, recupera el sitio e instala un stub nuevo (el salto E9 cambia de destino), y al desactivar deja en RVA 0x42AFD3 los bytes originales `F3 0F 2C C0 01 43 04` (la sonda responde «coincide»). El proceso 548 siguió Responding=True y los otros hooks gestionados por la UI no se tocaron.
- **Coste conocido:** el stub antiguo (256 bytes ejecutables dentro del proceso del juego) queda huérfano hasta que el juego termine; ya no está referenciado por ningún salto tras desactivar. Es la única secuela de una muerte abrupta de Crox.
- **Pruebas:** 34 tests automáticos pasan (12 core + 16 process + 6 desktop), 3 pruebas live manuales ignoradas por defecto (`live_hooks`, `live_lua`, `live_stale_patch`) y 0 avisos. La evidencia en vivo de esta ronda se ejecutó con el juego abierto y Crox 1.11.0 instalado activo; el motor de RE2 no cambió de direcciones.

## Novedades de Crox 1.11.0 — movimiento, transiciones e interacciones
- **Tarjetas vivas:** en Inicio, los héroes, «Mis juegos», populares, tendencias y momentos destacados responden al cursor con elevación, escala y halo suaves (0.16 s, easing cúbico). El carrusel mantiene su desplazamiento animado y el título del héroe entra con fundido y pequeño desplazamiento.
- **Barra lateral y barra superior:** píldoras de navegación con transición de opacidad/anchura, barra indicadora verde animada, iconos que crecen ligeramente al pasar el cursor; píldora de juego seleccionado animada. En la barra superior: Inicio, Buscar, Ayuda, Novedades, Reloj, cápsula Hazte Pro y controles de ventana con cambios de color, escala y halo progresivos.
- **Menú de perfil:** aparece deslizándose 10 px con fundido y sus filas iluminan el fondo de forma progresiva.
- **Avisos (toasts):** entran desde la derecha con fundido y salen suavemente antes de caducar; los errores siguen usando su color propio.
- **Cambio de pantalla:** fundido más ligero que antes, acompañado de un barrido fino verde menta, en lugar del oscurecimiento brusco previo.
- **Respeta tus preferencias:** todos estos efectos consultan «Efectos y animaciones» y «Reducir movimiento»; con ellos desactivados los cambios son instantáneos.
- **Motor:** preparada la recuperación de parches Crox obsoletos (si una instancia anterior no pudo restaurar sus hooks) antes de reinstalar; sin cambios en las direcciones verificadas de RE2. Se mantiene pendiente la validación en partida de los efectos de Sin Recargar/Objetos y la cobertura del resto de juegos.
- **Pruebas:** 34 tests automáticos pasan y 2 live ignorados; compilación debug/release sin avisos.

## Novedades de Crox 1.10.1 — mods revisados e información emergente
- **1.10.1 — corregido el sitio de Sin Recargar (revertido a 0x313585):** en 1.10.0 se cambió por error a 0x3134BD, la salida de la función A (0x313430, llamada desde 0x71517D/0x715192), que no es la ruta de disparo. El desensamblado en vivo muestra que la función B (0x3134E0) se llama desde 0x714FC0-0x714FD7 dentro del gasto de munición (`call 0x6fb130`, resta `ebx`, llama a B con el cargador de `[esi+7380]`); su retorno normal es 0x313585 y coincide con el AOB público `89 47 0C 5F 5E 59 C2 08 00 CC CC 53`. Crox 1.10.1 instala de nuevo el hook en **RVA 0x313585**; la salida alternativa 0x31356D no se toca. Prueba unitaria añadida para evitar la regresión.
- **Corregido Puntos de Habilidad Ilimitados:** se retiró el hook de lectura de 0x605CFF y se sustituyó por una escritura de datos verificada sobre `[0x117D120]+0xC1D8` (SP de la tabla pública) con valor 9.999.999. En PID 548 se observó 20→9999999 y la UI confirmó «memoria escrita y verificada».
- **Objetos ilimitados:** se confirmó que el RVA 0x5951AA es `itemReadOnUse-c` (patrón localizado en vivo en 0x9951B6, hook 12 bytes antes); el stub se contrastó línea a línea con la lógica pública de reposición de consumibles. El RVA 0x42AFD3 de Matar Rápido sigue confirmado en partida por el usuario.
- **Tarjeta de información del mod:** el badge circular amarillo con «i» ahora es un botón. Abre «Información del mod» con descripción, tipo de control, estado ON/OFF, atajo, rango/paso y disponibilidad real del motor; se cierra con Cerrar, Escape o clic fuera. Enlaces a la captura en [docs/capturas/crox-v1.10-info-mod.png](docs/capturas/crox-v1.10-info-mod.png).
- **Pruebas:** 34 tests automáticos pasan y 2 live ignorados; se añadió verificación en la sesión real del usuario de restauración de bytes al Detener y de los nuevos sitios parcheados/SP escrito.

---

## Novedades de Crox 1.9.1 — límite de tiempo en Lua

- **Protección contra bucles infinitos:** Lua 5.4 ahora instala un hook de depuración cada 10 000 instrucciones que detiene cualquier script (consola o `eval`) al superar el límite, por defecto **3000 ms** (configurable con `CROX_LUA_TIMEOUT_MS`, rango 50–30000 ms). El test unitario `infinite_loop_is_stopped_by_deadline` ejecuta `while true do end` y comprueba que se corta y que el motor sigue usable después. La UI muestra «Límite: 3 s por ejecución».

## Novedades de Crox 1.9.0 — consola Lua integrada

- **Consola Lua 5.4 dentro de la app:** menú de perfil → **Scripts Lua** abre un editor con ejecución, ejemplos y salida. Usa el sandbox ya incluido en `crox-process` (sin `os`, `io`, `package`, `debug`, `load`, `require`; máximo 256 KB) y la tabla `crox` (`base()`, `read_u32/read_u64`, `write_u32/write_u64` con cadenas de punteros verificadas y `log()`).
- **Modo conectado:** si hay una sesión del motor real activa, los scripts se ejecutan contra el proceso del perfil verificado (RE Revelations 2 v5.00) con relectura de cada escritura. Sin sesión, funciona como sandbox Lua puro. En la validación con PID 548 el script leyó `base=4194304`; la lectura de salud devolvió el error honesto de puntero intermedio nulo porque el proceso estaba en el menú principal (sin etapa cargada).
- **Límite de ejecución (1.9.1):** hook de depuración cada 10 000 instrucciones; **3000 ms** por defecto (`CROX_LUA_TIMEOUT_MS`, 50–30000 ms). Un bucle infinito se aborta con «tiempo limite excedido» y el motor queda reutilizable; probado por `infinite_loop_is_stopped_by_deadline` y mostrado en la consola («Límite: 3 s por ejecución»).
- Captura: [docs/capturas/crox-v1.9-scripts-lua.png](docs/capturas/crox-v1.9-scripts-lua.png).

## Novedades de Crox 1.8.2 — ajustes visuales y juegos sin mods

- **Pro:** las reseñas de la banda verde ahora se ajustan en varias líneas dentro de cada tarjeta (layout con ancho máximo), sin desbordar el banner.
- **Mods:** los botones de atajo ya no están pegados al borde; se añadió margen derecho real, iconos de fijar/eliminar siempre visibles y fuera de la zona del botón de atajo (se corrige también la superposición de áreas clicables). En modo compacto el atajo tiene 16 px de margen.
- **Juegos sin mods:** la barra lateral y la fila «Mis juegos» muestran solo los 13 juegos con soporte; Aniimo y Dota 2 quedan en Biblioteca → «Iniciar sin mods». Si se abren por búsqueda, ven una página dedicada con portada oficial, mensaje «Iniciar sin mods» y botón de lanzamiento sin inyección, sin lista de mods vacía ni fondo de bloques de color. Se usa la cabecera oficial de Aniimo descargada de Steam.

## Novedades de Crox 1.8.1 — corrección del hook Matar Rápido

- **Corrección de seguridad del motor:** el stub x86 de «Matar Rápido» ya no reutiliza la variable local `[esp+0x2C]` del juego para inyectar `100000.0f`; ahora carga el literal desde el propio stub (`movss xmm0,[abs32]` al final del stub). Se evita modificar estado de pila ajeno al hook. Verificado con test unitario y prueba live de instalación/rollback en RE Revelations 2 PID 548. El efecto en gameplay de los 4 hooks sigue pendiente de validar.

## Novedades de Crox 1.8.0 — paridad visual con Wand 12.82.0

- **Crox Pro / «Hazte Pro» rediseñado:** página a pantalla completa con campo de estrellas, caballero/águila a la izquierda y astronauta a la derecha, logotipo CROX PRO, titular de tres líneas, CTA blanca con halo suave, 9 tarjetas de funciones en cuadrícula centrada de 962 px (302×382 px por tarjeta, separación 28/31 px), CTA fija inferior al desplazar, tarjetas de plan Básico/Pro (USD 7.99/mes o 69.99/año de referencia, activación local de demostración), banda de opiniones y tabla comparativa. Se usan los recursos gráficos de la instalación local de Wand para las viñetas estáticas y las tarjetas de «Features»; la marca visible de la app sigue siendo CROX.
- **Biblioteca como Wand:** título «Mis juegos», buscador con botón circular «Ir», filtros Todos/Favoritos, orden Jugado recientemente/A-Z, vista de cuadrícula o lista, y dos secciones separadas: **«Listo para jugar 13»** (solo juegos con mods reales) y **«Iniciar sin mods 2»** (**Aniimo** y **Dota 2**, sin controles ni plantillas ficticias). Esos dos juegos se inician sin inyectar nada; el detalle ya no inventa mods. Portadas oficiales de Steam y pieza gráfica propia para Aniimo.
- **Pulse:** hero morado con cohete de cristal, pestañas moradas, podio 1/2/3 con arte de juego y botón «» Boost», filas 4–6 con botón circular «»», riel de recompensas diarias/racha/invitación. Los votos y la recompensa diaria siguen siendo locales y persistentes.
- **Mejores momentos:** fila «Popular en la comunidad» con miniaturas 318×158, avatar y etiqueta #Game event; «Tus mejores momentos» con buscador tipo píldora e interruptores circulares; panel «Features» con las cuatro viñetas originales; barra de filtros compacta; «Ver ficha», favoritos, agrupación, búsqueda, respaldo JSON y archivos reales de la carpeta de capturas se conservan.
- **Mapas:** galería con solo los **8 juegos con mapas** de Wand (Mis juegos 8), tarjetas de 216 px con portada, título y estrella; orden Populares por defecto; sección «Todos» con el resto de mapas propios; explorador con panel de 304 px, progreso, filtros, checklist, zoom, arrastre y pines.
- **Análisis REA del instalador de Wand:** documentado en [docs/REA_WAND_SETUP.md](docs/REA_WAND_SETUP.md). `Wand-Setup.exe` es un stub .NET/WinForms de descarga; el ASAR de Wand 12.82.0 se extrajo con REA para auditar recursos y textos. Sin Ghidra/JDK en esta máquina, no se descompiló el motor nativo.
- **Motor real sin cambios en 1.8:** siguen verificados **3 mods por escritura de memoria** y **4 hooks x86 con instalación/rollback** en RE Revelations 2; Mega XP y los otros 12 juegos siguen bloqueados honestamente. Crox no copia DLL ni trainers de WeMod.

### Capturas Crox 1.8

| Crox Pro (cabecera) | Crox Pro (tarjetas) |
|---|---|
| ![Pro](docs/capturas/crox-v1.8-pro-hero.png) | ![Tarjetas Pro](docs/capturas/crox-v1.8-pro-tarjetas.png) |
| Biblioteca | Biblioteca: Iniciar sin mods |
| ![Biblioteca](docs/capturas/crox-v1.8-biblioteca.png) | ![Sin mods](docs/capturas/crox-v1.8-biblioteca-sin-mods.png) |
| Pulse | Mejores momentos |
| ![Pulse](docs/capturas/crox-v1.8-pulse.png) | ![Momentos](docs/capturas/crox-v1.8-mejores-momentos.png) |
| Mapas |
| ![Mapas](docs/capturas/crox-v1.8-mapas.png) |

---

## Novedades de Crox 1.7.0

| Área | Qué incluye |
|---|---|
| **Motor de hooks x86** | Nuevo [crates/crox-process/src/hooks.rs](crates/crox-process/src/hooks.rs): recetas por versión con RVA y bytes esperados, stubs x86 propios (No Reload, Unlimited Items, Fast Kill, Skill Points), asignación de stub ejecutable, suspensión de hilos, VirtualProtectEx, parche E9 rel32 + verificación y rollback transaccional a los bytes originales. |
| **Runtime ampliado** | NativeRuntime valida el PE TimeDateStamp (0x5C9057AC) y el tamaño de imagen; combina operaciones de memoria (tick ~60 ms) con hooks instalados; attach, set_mod, detach y Drop restauran y liberan stubs. El perfil RE2 expone 7 mods (3 memoria + 4 hooks). |
| **Lua 5.4 propio** | [crates/crox-process/src/lua_engine.rs](crates/crox-process/src/lua_engine.rs) con mlua 0.10 (vendored): API crox.base, read_u32/write_u32/read_u64/write_u64, log; sandbox que anula os/io/package/debug/dofile/loadfile/load/require; límite de script 256 KB. **Aviso:** no hay timeout de instrucciones; no ejecutes scripts que no hayas revisado. Ejemplos en [scripts/](scripts/) y CLI en [examples/run_script.rs](crates/crox-process/examples/run_script.rs). |
| **Escáner AOB** | Módulo [crates/crox-process/src/aob.rs](crates/crox-process/src/aob.rs): patrones con comodines ??/?, búsqueda y pruebas; base para localizar firmas en futuras builds. Aún no aplicado automáticamente a perfiles. |
| **Ajustes reales de Windows** | «Minimizar al cerrar» intercepta el cierre y minimiza a la barra de tareas (sin bandeja); «Iniciar Crox al iniciar sesión» crea/elimina el valor HKCU\Run; «Iniciar minimizado al arrancar con Windows» añade --minimized. Canal de lanzamientos, Discord y «Buscar actualizaciones» se etiquetan como preferencias locales/aviso de releases, sin simular servicios. |
| **Más pruebas y documentación** | 34 tests pasan (12 core + 16 process + 6 desktop) y 3 pruebas reales manuales ignoradas por defecto (live_hooks, live_lua, live_stale_patch); 0 warnings. Nuevo [docs/SCRIPT_ENGINE.md](docs/SCRIPT_ENGINE.md); incluye el test de corte de bucle infinito en Lua. |
| **Resto de la app** | Splash animado, Mapas (galería + explorador), Mejores momentos, Pulse con Boosts locales, Crox Pro original de 9 tarjetas, 400 controles reales de 13 juegos, biblioteca dinámica Steam/Epic, 13 temas y landing React/JSX actualizada a 1.9.1. |

## Capturas de Crox 1.7.0

| Configuración General: etiquetas reales y v1.7.0 | RE2 conectado: 4 hooks x86 activos (PID 548) |
|---|---|
| ![Configuración General](docs/capturas/crox-v1.7-configuracion-general.png) | ![Motor de hooks](docs/capturas/crox-v1.7-motor-hooks.png) |

Capturas de la interfaz 1.6 conservadas: [splash](docs/capturas/crox-v1.6-splash.png), [inicio](docs/capturas/crox-v1.6-home.png), [Mapas galería](docs/capturas/crox-v1.6-mapas.png), [explorador RE4](docs/capturas/crox-v1.6-mapa-explorador.png), [Mejores momentos](docs/capturas/crox-v1.6-mejores-momentos.png), [Pulse](docs/capturas/crox-v1.6-pulse.png), [Pro](docs/capturas/crox-v1.6-pro-hero.png), [Pro beneficios](docs/capturas/crox-v1.6-pro-beneficios.png). Del motor de memoria 1.5: [conectado a RE2](docs/capturas/crox-v1.5-motor-real.png) y [mapa interactivo](docs/capturas/crox-v1.5-mapa-interactivo.png). Base 1.4: [inicio](docs/capturas/crox-v1.4-home.png), [ficha RE Requiem](docs/capturas/crox-v1.4-ficha-juego.png), [búsqueda](docs/capturas/crox-v1.4-busqueda.png), [Pro activo](docs/capturas/crox-v1.4-pro-activo.png).

Comparativas en vivo Wand 12.82.0 vs Crox: [mods de RE Requiem](docs/comparativas/comparativa-wand-crox-mods-1.4.png), [Pro original](docs/comparativas/comparativa-wand-crox-pro-1.4.png), [inicio](docs/comparativas/comparativa-wand-crox-inicio.png), [búsqueda](docs/comparativas/comparativa-wand-crox-busqueda.png), [Configuración](docs/comparativas/comparativa-wand-crox-configuracion.png).

## Motor propio: memoria, hooks x86 y Lua

### 1. Conexión y perfil
1. **Jugar / Detener** en la ficha de RE Revelations 2 busca rerev2.exe; si ya está abierto (p. ej. lanzado desde Steam), se conecta a su PID; si no, lo lanza vía Steam.
2. NativeRuntime::attach lee el módulo principal y exige tamaño **18.939.904 bytes** y PE TimeDateStamp **0x5C9057AC** (build Steam v5.00 x86). Si no coincide, rechaza con error y no escribe.
3. Al pulsar **Detener** se desinstalan todos los hooks (bytes originales restaurados y verificados), se liberan stubs y todos los toggles vuelven a OFF.

### 2. Operaciones de memoria (verificadas)
- **Salud ilimitada** (jjd84fso): cadenas [0x1167EAC, 0x20/0x24, 0x1A08], máximo en +0x1A0C; escribe max si 0 < hp < max (no resucita un 0). Tick ~60 ms.
- **BP ilimitados** (btiie89b): [0x117D120, 0xE88], i32 → 9.999.999.
- **Oro ilimitado** (9qhqe2ql): [0x117D120, 0xBA08], i64 → 9.999.999.

### 3. Hooks inline x86 (instalación y rollback verificados; 1.10.1)
| Mod | ID | RVA | Bytes originales esperados |
|---|---|---|---:|
| Sin Recargar | 9qtu0axl | 0x313585 | 5 B: 89 47 0C 5F 5E |
| Objetos ilimitados (usar objeto) | 7ce0se0e | 0x5951AA | 5 B: 83 C4 04 84 C0 |
| Objetos ilimitados (habilidades) | 7ce0se0e | 0x2DEF3F | 6 B: 83 78 0C 00 74 11 |
| Objetos ilimitados (lanzar subarma) | 7ce0se0e | 0x3152C8 | 5 B: 89 47 0C 85 C0 |
| Matar Rápido | l79xdb9y | 0x42AFD3 | 7 B: F3 0F 2C C0 01 43 04 |

**Datos (1.10.1):** Puntos de Habilidad Ilimitados `7huorm9n`: `[0x117D120, 0xC1D8]`, u32 congelado en 9.999.999 (sin hook de código). La receta `HookKind::SkillPoints` permanece solo como código histórico de stub no incluido en el perfil.

Cada receta valida los bytes originales antes de tocar nada, crea un stub ejecutable propio con la lógica del mod y el retorno al flujo original, escribe un salto E9 rel32 + relleno, relee para verificar y revierte si algo falla. Los stubs son código propio generados por Crox, no código extraído de Wand/WeMod. Diseño, límites y riesgos: **[docs/MEMORY_ENGINE.md](docs/MEMORY_ENGINE.md)**.

### 4. Scripting Lua 5.4
- LuaEngine::new() abre un estado Lua con la API crox; run_for_process(pid, script) carga crox.base con la dirección base del módulo y permite leer/escribir memoria del proceso de forma explícita.
- Ejemplos: scripts/sonda_base.lua (lee MZ y registra la base), scripts/re2_leer_estado.lua, scripts/re2_fijar_salud.lua, scripts/re2_oro_bp.lua. CLI: cargo run -p crox-process --example run_script -- <pid> scripts/sonda_base.lua.
- **Límites honestos:** la consola Lua ya está integrada y acotada a 3 s por ejecución; no hay sandbox de memoria por script ni cargador de addons Lua de Wand ni compatibilidad con sus trainers. La tabla `crox` escribe solo con una sesión del motor real activa y verifica cada escritura. La ejecución de scripts es una herramienta para desarrolladores, bajo tu cuenta y riesgo. Detalles y evidencia: **[docs/SCRIPT_ENGINE.md](docs/SCRIPT_ENGINE.md)**.

## Los 400 controles reales, juego por juego

| Juego | Steam AppID | Controles | Estado en Crox 1.7.0 |
|---|---:|---:|---|
| Monster Hunter Wilds | 2246340 | 59 | Solo metadatos; ON bloqueado |
| FINAL FANTASY VII REBIRTH | 2909400 | 58 | Solo metadatos; ON bloqueado |
| Resident Evil 4 | 2050650 | 57 | Solo metadatos; ON bloqueado |
| Lost Soul Aside | 3378960 | 39 | Solo metadatos; ON bloqueado |
| The Last of Us Part II Remastered | 2531310 | 31 | Solo metadatos; ON bloqueado |
| Resident Evil Requiem | 3764200 | 29 | Solo metadatos; ON bloqueado |
| FINAL FANTASY XVI | 2515020 | 26 | Solo metadatos; ON bloqueado |
| Resident Evil Village | 1196590 | 23 | Solo metadatos; ON bloqueado |
| Marvel's Spider-Man 2 | 2651280 | 22 | Solo metadatos; ON bloqueado |
| Marvel's Spider-Man: Miles Morales | 1817190 | 22 | Solo metadatos; ON bloqueado |
| Solo Leveling: ARISE OVERDRIVE | 2373990 | 19 | Solo metadatos; ON bloqueado |
| **Resident Evil Revelations 2** | **287290** | **8** | **7 habilitados: 3 memoria verificados + 4 hooks instalados/rollback (efecto en gameplay por validar); Mega XP bloqueado** |
| Mafia: Definitive Edition | 1030840 | 7 | Solo metadatos; ON bloqueado |
| **Total** | | **400** | **3 verificados en ejecución · 4 hooks instalados/rollback · 1 bloqueado en RE2 · 392 sin perfil** |

Reparto: 246 toggle, 68 slider, 65 number, 10 button, 1 selection, 10 incremental. Origen de los metadatos sin eludir la API de Wand: **[docs/DATA_PROVENANCE.md](docs/DATA_PROVENANCE.md)**. Investigación de trainers/scripts (19 tablas CE públicas analizadas, RVAs, diseño de cobertura futura con iced-x86): **[docs/TRAINERS_RESEARCH_1.6.md](docs/TRAINERS_RESEARCH_1.6.md)**.

## Arquitectura Rust y web

```text
Crox/
├─ Cargo.toml                  workspace Rust (versión 1.7.0)
├─ crates/
│  ├─ crox-core/               dominio, catálogo, 400 trainers reales, tema, almacenamiento JSON
│  │  ├─ data/trainers_real.json   13 juegos · 400 controles reales (125.856 B)
│  │  └─ src/{model,catalog,real_trainers,storage,theme,trainer,i18n}.rs
│  ├─ crox-process/            runtime.rs (memoria), hooks.rs (hooks x86), lua_engine.rs (Lua 5.4),
│  │                           aob.rs, platform.rs, steam/epic/scanner/launcher/audio/telemetry
│  │  ├─ examples/run_script.rs    CLI de scripts Lua
│  │  └─ tests/{live_hooks,live_lua}.rs  pruebas reales manuales (#[ignore])
│  ├─ crox-desktop/            eframe/egui: app.rs, startup.rs + 17 módulos en src/ui/
│  └─ …
├─ scripts/                    sonda_base.lua, re2_leer_estado.lua, re2_fijar_salud.lua, re2_oro_bp.lua
├─ assets/                     arte embebido (embedded/), fuentes, iconos
├─ installer/crox.nsi          instalador NSIS (HKCU, sin UAC, crox://)
├─ docs/                       ARCHITECTURE, MEMORY_ENGINE, SCRIPT_ENGINE, TRAINERS_RESEARCH_1.6,
│                              RUNTIME_ANALYSIS_REVELATIONS2, DATA_PROVENANCE, VISUAL_FIDELITY, capturas/
├─ web/                        landing React 19 + Vite + JSX (independiente del binario)
├─ build.ps1                   compilación GNU/MinGW offline + instalador + ZIP
└─ dist/                       artefactos de release (ignorado por git; se adjunta a Releases)
```

- **[docs/SCRIPT_ENGINE.md](docs/SCRIPT_ENGINE.md)** — Lua 5.4 embebido: API, sandbox, ejemplos, pruebas reales y límites.
- **[docs/MEMORY_ENGINE.md](docs/MEMORY_ENGINE.md)** — memoria + hooks x86, perfil RE2, API, pruebas y riesgos.
- **[docs/TRAINERS_RESEARCH_1.6.md](docs/TRAINERS_RESEARCH_1.6.md)** — tablas públicas, RVAs y hoja de ruta para más juegos.
- **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** — crates, flujo de datos, estado, UI, Pro y landing.
- **[docs/DATA_PROVENANCE.md](docs/DATA_PROVENANCE.md)** — origen y límites de los 400 controles.
- **[docs/WAND_ARCHITECTURE.md](docs/WAND_ARCHITECTURE.md)** / **[docs/VISUAL_FIDELITY.md](docs/VISUAL_FIDELITY.md)** — investigación de Wand 12.82 y paridad visual.
- **[web/README.md](web/README.md)** — landing React/JSX: desarrollo, build y despliegue.

Estado persistente: %APPDATA%/Crox/state.json (catalog_rev = 3): ajustes, biblioteca, mods, clips, sesiones, mapas, pines y estado Pro. No se sube nada a la nube. Crox no necesita Node.js ni web/ para ejecutarse.

## Crox Pro, Crox Pulse y el resto de la app

- **Pro original:** arte cósmico propio, 3 planes demo (Mensual 5,99 USD; Trimestral 14,99 USD; Anual 39,99 USD), 9 tarjetas ilustradas y 8 beneficios etiquetados como demostración. Estado local pro_demo_active/pro_plan; al activar por primera vez suma +5 Boosts. Sin pasarela de pago ni cargos.
- **Interfaz:** splash animado original, búsqueda tipo paleta, ficha inmersiva con portada, pestañas contextuales, Configuración fullscreen/compacta de 7 secciones, 13 temas y responsive 480–1600 px.
- **Mapas:** galería de 13 juegos + explorador procedural con 438 pines en RE4, progreso, filtros, zoom/arrastre, checklists y pines propios. Los mapas son ilustraciones procedurales propias, no réplicas de los mapas reales.
- **Mejores momentos:** tarjetas comunitarias de ejemplo, búsqueda, filtros, agrupación, modal, copia de seguridad JSON real en %APPDATA%/Crox/backups/clips-backup.json. No captura vídeo real todavía.
- **Pulse:** votación con Boosts local y persistente, podio, filtros, recompensa diaria (+8, una vez al día UTC) y racha; sin backend comunitario.
- **Biblioteca:** 15 juegos Steam reales en este PC (13 con trainer + Aniimo y Dota 2 con plantillas genéricas). Epic cubierto por tests sintéticos; no validado con un juego real aquí.

## Compilar, probar y empaquetar

Requisitos en Windows: Rust estable, toolchain x86_64-pc-windows-gnu y MinGW en el PATH. Para Lua 5.4 vendored con MinGW, build.ps1 exporta CC y AR apuntando a gcc.exe/ar.exe.

```powershell
# tests: 30 pasan; 2 live_* ignorados (requieren PID real)
cargo test --workspace --target x86_64-pc-windows-gnu --offline

# pruebas reales manuales contra RE Revelations 2 abierto (Steam v5.00 x86)
$env:CROX_TEST_PID = "<pid de rerev2.exe>"
cargo test -p crox-process --test live_hooks -- --ignored --nocapture
cargo test -p crox-process --test live_lua  -- --ignored --nocapture

# ejemplo CLI de script Lua
cargo run -p crox-process --example run_script -- <pid> scripts/sonda_base.lua

# compilar release / instalador + ZIP
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1 -Release
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1 -Installer
```

QA visual: CROX_WINDOW_SIZE=480x640 o --size=480x640; CROX_PRO_SCROLL=<px>; CROX_SPLASH_MS=<ms>; CROX_SKIP_SPLASH=1. Landing: cd web; npm install; npm run build; npm run preview. CI: .github/workflows/ci.yml; Pages: .github/workflows/pages.yml.

## Validación acumulada (1.7–1.12.1)

- **Recuperación de parche Crox huérfano (1.12.0, PID 548):** `live_stale_patch` plantó el hook Matar Rápido, abandonó el runtime sin Drop y una segunda sesión recuperó el salto E9 reemplazándolo por uno nuevo (destino distinto). Al desactivar, RVA 0x42AFD3 volvió a `F3 0F 2C C0 01 43 04` («coincide»), sin quedar salto E9; PID 548 Responding=True. Este resultado cubre la validación en vivo que quedó pendiente en 1.11.0.

- **Auditoría 1.10.1 sobre la partida real del usuario (rerev2.exe PID 548, Claire en juego):** Crox 1.9.1 tenía 6/8 activos; al pulsar Detener se verificó que los bytes en 0x313585, 0x42AFD3, 0x605CFF y 0x5951AA volvían a ser los originales. Con el build 1.10.0 se conectó el motor (7 mods verificados) y se activaron Sin Recargar, Objetos ilimitados y Puntos de Habilidad: 3/8 activos, bytes parcheados en 0x3134BD y 0x5951AA (0x313585 y 0x605CFF intactos), SP en pRaidBase+0xC1D8 = 9.999.999 (antes 20), BP 9.999.999 y Oro 9.999.999. El desensamblado posterior en vivo demostró que 0x3134BD no es la ruta de disparo; 1.10.1 reinstala Sin Recargar en 0x313585 y vuelve a validar instalación, bytes y rollback sobre PID 548. La confirmación de disparo/consumibles en partida sigue pendiente de prueba del usuario; Matar Rápido ya fue confirmado por el usuario. La consola integrada y el límite de 3 s se validaron también desde la UI instalada 1.9.1 (bucle infinito cortado con error legible).
- **35 tests pasan (12 core + 17 process + 6 desktop), 3 live manuales ignorados; 0 warnings.** La prueba `re2_has_three_audited_hooks` incluye ahora la aserción de regresión del RVA 0x313585. En 1.9.1 se añadió `infinite_loop_is_stopped_by_deadline`: `while true do end` con plazo de 120 ms se detiene en <2 s y `return 7 * 6` sigue devolviendo 42. Además, la consola integrada ejecutó `return 21 * 2` → 42 en sandbox y `crox.base()` → 4194304 contra el PID 548 real; la lectura de salud desde el menú principal devolvió el error honesto de puntero nulo. Las pruebas unitarias cubren parseo AOB, recetas y stubs de hooks, perfil y runtime, y la suite de UI/core.
- **Lua 5.4 real (PID 548 de rerev2.exe, Steam v5.00):** live_lua leyó el encabezado del módulo → MZ=9460301 (0x00905A4D little-endian), crox.base=0x400000; el CLI de ejemplo ejecutó scripts/sonda_base.lua con salida correcta. Proceso 548 siguió Responding.
- **Hooks x86 reales (PID 548):** live_hooks --ignored conectó el runtime (7 mods con parche o hook verificado en memoria), activó los 4 hooks, verificó sus bytes parcheados y luego los desactivó verificando la restauración de los bytes originales; 0 activos al final y proceso Responding.
- **Prueba de interfaz 1.7.0 en debug (1440×825):** con RE2 PID 548 abierto, Jugar mostró «Motor real conectado… PID 548 · 7 mods con parche o hook verificado en memoria». Se activaron los 4 hooks desde la UI (Sin Recargar F2, Objetos ilimitados F3, Matar Rápido F4, Puntos de Habilidad F7) → 4/8 activos, «Motor real · PID 548 · 4 parche(s) activo(s)» y toast de hook instalado/verificado. **Detener** desinstaló los hooks: 0/8 activos, sesión guardada, PID 548 Responding=True con 66 hilos. Captura: [crox-v1.7-motor-hooks.png](docs/capturas/crox-v1.7-motor-hooks.png).
- **Ajustes reales:** HKCU\Run se creó al activar «Iniciar Crox al iniciar sesión», incluyó --minimized al activar esa opción, y se eliminó al desactivar; «Minimizar al cerrar» minimizó la ventana dejando el proceso vivo. Los toggles se probaron en debug y el estado de prueba se limpió.
- **Distribución:** los tamaños y SHA-256 exactos del EXE release, instalador y ZIP se publican en la página de la release v1.7.0. Artefactos en dist/ y capturas reproducibles listadas arriba.

## Límites conocidos (sin adornos)

1. **Cobertura real:** 7 de 8 controles en RE Revelations 2 Steam v5.00 x86. De ellos, 4 son datos verificados (Salud, BP, Oro, SP) y 3 son hooks con instalación/rollback verificado. Matar Rápido está confirmado en partida por el usuario; Sin Recargar y Objetos ilimitados están corregidos y sus sitios de parcheo verificados en vivo, pero conviene confirmar su efecto con disparos/consumibles en una partida cargada. Los otros 12 juegos (392 controles) y Mega XP siguen bloqueados. No se afirma que funcionen.
2. **Hooks dependientes de versión:** los RVAs y bytes esperados corresponden a esta build x86 concreta (PE TimeDateStamp 0x5C9057AC, imagen 18.939.904 B). Otra build, idioma, actualización o multijugador/anti-cheat no están soportados. Los hooks modifican código en ejecución: pueden causar cierres, corrupción de partida o detección si se usan online. Úsalos solo offline, con cuenta propia y bajo tu cuenta y riesgo. Crox comprueba bytes originales y revierte si falla, pero no garantiza inmunidad frente a fallos del juego.
3. **Lua es herramienta de desarrollador:** no hay editor en la UI, ni límite de tiempo de ejecución/instrucciones, ni compatibilidad con los scripts propietarios de Wand/WeMod. No ejecutes scripts de terceros sin revisarlos. live_hooks y live_lua están ignorados por defecto porque requieren un PID real de RE2 v5.00; no se ejecutan en CI.
4. **La investigación no es cobertura:** [docs/TRAINERS_RESEARCH_1.6.md](docs/TRAINERS_RESEARCH_1.6.md) documenta 19 tablas públicas y una hoja de ruta con iced-x86/AOB/rollback, pero no se han convertido en perfiles funcionales para más juegos. No se copian DLL empaquetadas de Wand/WeMod ni se elude su backend autenticado.
5. **El resto de la app es local/demo:** Crox Pro no cobra ni conecta cuentas/Discord/App Remote; Pulse y comunidad de Mejores momentos no tienen backend; la captura de clips es local/simulada; los mapas son procedurales y no teletransportan en el juego. Biblioteca Epic sin validar con juego real en este PC.
6. **Riesgos de usar memoria:** escribir Salud/BP/Oro modifica el estado del juego en memoria y puede alterar el guardado o la nube de Steam. El tick de ~60 ms reduce daño pero no garantiza inmunidad entre ticks frente a golpes letales.

Créditos de arte, fuentes y datos: [assets/README.md](assets/README.md), [tools/README.md](tools/README.md), [LICENSE](LICENSE).
