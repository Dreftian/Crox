# Análisis en vivo — Resident Evil Revelations 2 con Wand 12.82.0

> Evidencia recogida el **2026-12-28 entre las 17:01 y las 17:04 (America/Lima)** en este PC, con `rerev2.exe` (Steam AppID 287290, gameId Wand 80) lanzado desde la interfaz de Wand. Todo el análisis fue **de solo lectura** sobre procesos y archivos locales; no se compraron planes, no se modificaron protecciones ni se extrajeron credenciales. Las DLL y el trainer son propiedad de WeMod/Wand y **no se redistribuyen en Crox**.

## 1. Resumen ejecutivo

Wand no aplica los mods dentro de Electron: al pulsar **Jugar** descarga un **trainer nativo x86** y lo carga, junto con su pila de plugins nativos, **dentro del proceso del juego**. El botón de cada mod se traduce en una orden local al plugin `TrainerLib` dentro del juego. Crox 1.4 ya tiene los 8 controles reales de Revelations 2 (extraídos de la caché; 400 en total de 13 juegos), pero **sigue sin inyectar nada**: para igualar la ejecución real haría falta un backend nativo propio por arquitectura y versión del juego, con implicaciones legales y de antivirus que se detallan al final.

## 2. Lo observado, paso a paso

| Momento | Evidencia |
|---|---|
| Página del juego en Wand | 8 mods reales; captura `docs/evidencia/re2-wand-ficha-8-mods.png` |
| Clic en **Jugar** | Modal promocional de prueba/Pro (mal renderizado, con X); al cerrarlo, el botón pasa por `Carg…` y a los ~10–15 s aparece `rerev2.exe`. |
| Proceso del juego | PID 14140, padre **steam.exe** (PID 15960), línea de comandos `"…\rerev2.exe" -console`, 111 hilos, ~222 MB. `rerev2.exe` es **WoW64 (32 bits)**. |
| Servicio auxiliar | `WandAuxiliaryService.exe` PID 18272, hijo del renderer 16692. Abre TCP `192.168.18.4:57797 → 23.11.35.158:80` (WAN). |
| Puerto local de Wand | El renderer 16692 escucha en `127.0.0.1:60801` (coincide con `%APPDATA%\Wand\service-ports.json`). |
| Conexión dentro del juego | El propio PID 14140 mantiene `127.0.0.1:57798 → 127.0.0.1:60801` (ESTABLISHED) mientras el juego está abierto. |
| Sesión | `%LOCALAPPDATA%\Wand\dumps\sessions\26ecb9e4-b933-4df1-96d9-960da6a84146.json`: `{"titleId":"80","createdAt":"2026-12-28T22:01:22.228Z"}`. |
| Trainer descargado | `%APPDATA%\Wand\App\trainers\Trainer_30628_64a1cd0bb2.dll` — 1 869 432 B, creado 17:01:22. SHA-256 `64a1cd0bb250a71dd5e259d14736f75e786458276f4ab348823d4d7f2f52b2b2` (coincide con el sufijo del nombre). |
| Estado en Wand | El botón pasa a **Jugando**; los toggles se habilitan; `Salud ilimitada` (F1) pasa a ON amarillo (también en la sección Fijados, es el mismo mod). Captura `docs/evidencia/re2-wand-playing-salud-on.png`. |

### Carga de módulos dentro de `rerev2.exe`

La enumeración desde PowerShell de 64 bits solo veía 7 módulos WoW64; usando `EnumProcessModulesEx(..., LIST_MODULES_ALL)` desde Python/PSAPI se vieron **120 módulos**. Además de los del juego, Steam y Windows, aparecen:

- `…\Wand\app-12.82.0\resources\app.asar.unpacked\static\unpacked\trainerlib\tophat_service_x86.dll` (6 929 496 B)
- `…\trainerlib\TrainerLibPlugin_x86.dll` (2 235 480 B)
- `C:\Users\Dreitz\AppData\Roaming\Wand\App\trainers\Trainer_30628_64a1cd0bb2.dll` (el trainer descargado)
- `…\trainerlib\InputCapturePlugin_x86.dll` (1 961 560 B)
- `…\trainerlib\OverlayPlugin_x86.dll` (2 504 792 B)
- `C:\ProgramData\obs-studio-hook\we-graphics-hook32.dll` (245 560 B, hook gráfico para overlay/captura)

`%LOCALAPPDATA%\Wand\app-12.82.0\…\trainerlib` incluye además `CELib_x86/x64.dll`, `CodeDecompilerPlugin_x64.dll`, `ContractRuntimePlugin_x86/x64.dll`, `LuaExecutorPlugin_x64.dll`, `UnityCodeReaderPlugin_x64.dll`, `TrainerHost_x86.exe`, `TrainerHost_x64.exe` y stubs. La variante cargada aquí es siempre **x86**, porque `rerev2.exe` es de 32 bits.

### El trainer descargado

- Formato: **PE32 nativo (x86), DLL**, 10 secciones. Secciones con nombres no estándar (vacías o sin nombre) y secciones `.wemod` (VSIZE 2 662 400, tamaño en disco 0) y `.boot` (1 734 656 B).
- Directorio de exportes: 1 función (RVA `0x1BD0`), nombre de DLL `Trainer.dll`. Importa `kernel32.dll` y resuelve el resto dinámicamente. Las cadenas de los mods no son legibles en claro (empaquetado/protegido); no se desempaquetó ni ejecutó fuera de Wand.
- Metadatos internos visibles: `WeMod LLC`, `Trainer.dll`.
- Tras activar `Salud ilimitada` **no se volvió a escribir** ningún archivo en `trainers/`; el cambio ocurre en caliente contra el proceso cargado.

### Qué pasa al pulsar un mod: trazas de Wand

El archivo `%LOCALAPPDATA%\Wand\logs\tophat\2026-12-28T22-01-36Z-26ecb9e4.traces.otlp` (telemetría local OTLP del servicio `tophat-service`, versión `rerev2`) registró el arranque de la pila:

- `tophat.transport.mode = tophat-session`; RPC `tophat.TophatService`; `wand.init.load_library_resolved`: «DLL loaded into host process: …TrainerLibPlugin_x86.dll».
- `TrainerLib` se inicializa con `plugin_init returned 0`, «Plugin command table parsed (7 commands)», descriptor `TrainerLib v1.0.0`, y se registran 7 comandos. Entre las cadenas del trace aparecen `trainer_run_mod_json` y `trainer_push_client_req_from_json`; la activación de un mod viaja como **petición JSON de TrainerLib** (con `wand.request_id`) hacia el plugin que está dentro del juego.
- `InputCapturePlugin_x86.dll` carga con 3 comandos; aparece `capture_start`. Es el encargado de leer los atajos (F1…F7 en este juego).
- `OverlayPlugin_x86.dll` y `we-graphics-hook32.dll` explican el overlay HUD y los clips (junto al subsistema OBS/FFmpeg que ya existe en `capture/`).

En resumen, el flujo real es: **UI Wand → (puerto local 60801 / sesión tophat) → `tophat_service_x86.dll` dentro de `rerev2.exe` → plugin TrainerLib → `trainer_run_mod_json` → trainer DLL aplica el parche en la memoria del juego**. La conexión TCP del propio PID del juego a `127.0.0.1:60801` es coherente con este puente dentro del proceso.

## 3. Experimento de memoria (± memoria del juego)

Se tomaron tres instantáneas de solo lectura de las regiones legibles comprometidas de `rerev2.exe` con `ReadProcessMemory` (609,1 MB por instantánea: 1 282 / 1 202 / 1 201 regiones): OFF1 → ON (`Salud ilimitada`, F1) → OFF2, con 1,5 s de espera entre cada paso.

- Cambios de hash: **278 regiones** OFF1→ON, **165** ON→OFF2, **274** OFF1→OFF2. Hay mucho ruido del propio juego (heap, gráficos, carga de recursos): 150–154 regiones privadas cambian en cada transición y 143 cambian en ambos sentidos.
- En memoria **IMAGE** (módulos mapeados) cambiaron 34 regiones en OFF1→ON, pero solo **6** también en ON→OFF2: `0x401000` (14 934 016 B de la imagen de `rerev2.exe`, base `0x400000`), `0x52B55000`, `0x539C8000`, `0x54998000`, `0x56D9C000`, `0x7714B000` (las cinco últimas con protección lectura/escritura, coherentes con páginas de datos/recursos de DLL, no necesariamente código).
- Apareció una nueva región ejecutable privada de 4 KB en `0x1C90000` (RWX) durante el estado ON.
- **Lectura honesta:** el experimento demuestra que Wand mantiene la pila nativa cargada y que activar un mod provoca cambios observables en memoria; **no permite atribuir con certeza un byte concreto a la lógica de “Salud ilimitada”** porque el juego seguía en una ventana negra/cargando y el ruido de fondo es alto. Para aislar el parche exacto (patrón AOB/instrucción) haría falta repetir en gameplay estable, con varias activaciones y comparación de las páginas de código modificadas.
- No se debe confundir este experimento con una prueba de juego completada: **no se pudo verificar en partida** que la salud fuera realmente ilimitada.

## 4. Cierre: caída del juego y estado de Wand

- La ventana de `rerev2.exe` estuvo **en negro** desde el lanzamiento hasta el cierre (captura `docs/evidencia/re2-ventana-juego-negra.png`); el proceso respondía y consumía CPU. El diálogo promocional de prueba gratuita apareció al pulsar Jugar y se cerró con su X; no impidió la carga.
- A las **17:04:16**, `rerev2.exe` (PID 14140) terminó. El Visor de eventos de Windows registró *Application Error* 1000: `rerev2.exe`, versión 0.0.0.0, módulo con errores `unknown`, código `0xc0000005` (infracción de acceso), desplazamiento `0x0000000000000000`. El trace de tophat quedó con `finalizedOutcome: error`, `dump: true`, `terminal: true`.
- La UI de Wand siguió mostrando **Jugando** con los toggles vueltos a OFF; el puerto `57798` y los módulos inyectados desaparecieron. Es un estado obsoleto de la UI tras el cierre del proceso.
- **No se ha establecido la causa** de la caída: pudo ser un problema de arranque del juego en este PC, el black screen, un fallo del overlay/hook o la interacción con los toggles. No se repitió aún un lanzamiento limpio sin mods para comparar; por tanto no debe atribuirse a Crox ni afirmarse que los mods funcionaron en partida.

## 5. Qué implicaría llevarlo a Crox (y qué no se ha hecho)

1. **Metadatos y UI ya integrados:** Crox 1.4 contiene los 8 controles reales de Revelations 2 y los 400 de los 13 juegos (nombres ES/EN, tipos toggle/slider/número/botón/selección/incremental, rangos, atajos y descripciones). Es lo que corresponde a la capa de catálogo/controles locales.
2. **Backend de ejecución nativo:** para inyectar de verdad haría falta un runtime propio equivalente a la pila observada: cargador/ajustador de arquitectura (x86/x64), servicio local que abra el proceso, resolución de versiones y firmas del juego, lector/escritor de memoria, gestor de hotkeys y un módulo HUD/overlay. Crox hoy **no** puede usar las DLL de Wand: son binarios propietarios de WeMod/Wand, su redistribución no está autorizada y podrían activar antivirus/anti-trampas.
3. **Trainers por juego:** el archivo descargado es un binario protegido/empaquetado que corresponde a una versión concreta del juego. Sería necesario obtener trainers propios o arreglos de memoria documentados y probar cada build; los datos de la caché local no incluyen `target`, `loaderArgs` ni el binario del trainer.
4. **Riesgo:** cualquier inyección en un juego con DRM/anti-trampas o multijugador puede provocar cierres, sanciones o detección de malware. La decisión de implementarlo debe tomarse con esa información y con pruebas en un juego offline.

Crox 1.4 **no** incorpora ninguna DLL de Wand ni ejecuta el trainer. Este documento es la especificación de lo observado para una futura implementación nativa responsable.

## Archivos de evidencia en el repositorio

- `docs/evidencia/re2-wand-ficha-8-mods.png` — ficha de Revelations 2 en Wand antes de jugar.
- `docs/evidencia/re2-wand-playing-salud-on.png` — estado `Jugando` con `Salud ilimitada` en ON.
- `docs/evidencia/re2-ventana-juego-negra.png` — ventana del juego durante la prueba.
- `docs/evidencia/re2-modulos-cargados.txt` — salida de PSAPI con los módulos cargados.