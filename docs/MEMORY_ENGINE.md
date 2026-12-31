> **Nota 1.11.1:** recuperación de parche Crox huérfano validada en vivo (PID 548). Si el sitio contiene E9+NOPs+trailer de Crox, `hooks::install` restaura los bytes esperados, reemplaza el salto por un stub nuevo y guarda `original = recipe.expected` (no el E9 viejo), de modo que desactivar vuelve a los bytes reales del juego. El stub antiguo de 256 B queda asignado pero sin referencias hasta que termine el juego. Prueba: `cargo test -p crox-process --test live_stale_patch --target x86_64-pc-windows-gnu --offline -- --ignored --nocapture` con `CROX_TEST_PID`.

> **Nota 1.10.1:** Sin Recargar usa el RVA **0x313585**, retorno normal de la función B de gasto de munición (llamada desde 0x714FC0-0x714FD7). En 1.10.0 se cambió por error a 0x3134BD, que pertenece a otra función (A, 0x313430) y no arreglaba el disparo; 1.10.1 lo revierte. Puntos de Habilidad Ilimitados ya no usa hook: congela `[0x117D120, 0xC1D8]` (u32) en 9.999.999. Quedan 3 hooks x86 (Sin Recargar en 0x313585, Objetos ilimitados en 0x5951AA, Matar Rápido en 0x42AFD3) y 4 operaciones de datos; ver README y la tarjeta amarilla «i» de cada mod.

# Motor de memoria real — Crox 1.5.0

Crox 1.5.0 incorpora un motor de lectura/escritura de memoria de procesos en Rust puro (`crates/crox-process/src/runtime.rs`) para aplicar de verdad controles de trainer en juegos nativos de Windows. La cobertura verificada de esta release es **Resident Evil Revelations 2 (Steam v5.00, x86)** con **3 controles**.

> **Alcance real**: 3 de 400 controles (Salud ilimitada, BP ilimitados, Oro ilimitado) escriben y verifican memoria en la build probada. El resto de controles de RE Revelations 2 y los de los otros 12 juegos con trainer siguen siendo metadatos locales y la interfaz impide marcarlos como ON.

## Por qué antes no funcionaba

- Hasta Crox 1.4, `start_session` solo abría el juego e invocaba `SafeLocalBackend::attach`, un backend simbólico que no abría el proceso ni escribía memoria.
- Los toggles cambiaban `ModKind::Toggle { enabled }` en el estado local; los hotkeys F1–F9 y el remoto hacían lo mismo.
- Crox 1.4 no cargaba ninguna DLL en el juego. Wand sí lo hace: al lanzar RE Revelations 2 desde Wand 12.82.0 se observaron `tophat_service_x86.dll`, `TrainerLibPlugin_x86.dll`, `InputCapturePlugin_x86.dll`, `OverlayPlugin_x86.dll`, `we-graphics-hook32.dll` y el trainer empaquetado `Trainer_30628_64a1cd0bb2.dll` (ver [RUNTIME_ANALYSIS_REVELATIONS2.md](RUNTIME_ANALYSIS_REVELATIONS2.md)). Crox no reutiliza ni desempaqueta esos binarios propietarios.

## Arquitectura del motor

```text
UI / hotkeys / remoto
        │ set_mod_toggle(game_id, mod_id, enabled)
        ▼
CroxApp (crates/crox-desktop/src/app.rs)
        │ start_session → attach(pid, steam_app_id)   ó   poll_runtime_attach
        ▼
NativeRuntime (crates/crox-process/src/runtime.rs)
  ├─ OpenProcess(PROCESS_QUERY_INFORMATION|VM_OPERATION|VM_READ|VM_WRITE)
  ├─ K32EnumProcessModules + K32GetModuleInformation → valida exe, x86 y tamaño de imagen
  ├─ resolve_chain([root, offs…]) → punteros u32 con ReadProcessMemory
  ├─ apply_op(MemoryOp) → lectura, comprobación, WriteProcessMemory, relectura
  └─ tick() cada ≥60 ms → reaplica operaciones activas mientras haya sesión
```

- `NativeRuntime::attach(pid, steam_app_id)` solo acepta un perfil cuyo `steam_app_id` esté registrado. Comprueba que el módulo principal tenga el tamaño esperado antes de permitir escrituras. Si no coincide, devuelve error y bloquea reintentos.
- `set_mod` solo devuelve `Ok` cuando la escritura y la relectura se verifican. La UI solo pone ON tras ese `Ok`.
- `tick()` reaplica las operaciones activas; la UI solicita repintado a ~80 ms mientras hay una sesión conectada.
- `stop_session` desactiva el motor, deja de escribir y devuelve todos los toggles del juego a OFF en el estado local. Al arrancar Crox 1.5 se limpian los ON fantasma que hubiera dejado Crox 1.4.
- Sin sesión, o con un mod sin parche verificado, el intento de activación deja el toggle en OFF y muestra un toast de error.

## Perfil Resident Evil Revelations 2

- Steam AppID: **287290**; Wand game id 80; trainer id 30628.
- Ejecutable: `rerev2.exe` (PE32 x86, WoW64).
- Build verificada: Steam v5.00, PE TimeDateStamp `0x5C9057AC`, imagen principal **18.939.904 bytes**, base `0x400000`. Otra build no está soportada.
- Los offsets son fijos para esa build; no se usan patrones AOB genéricos en esta release.

| Mod (id) | Operación | Ruta / punteros | Evidencia en vivo (PID 20004) |
|---|---|---|---|
| Salud ilimitada (`jjd84fso`) | `FreezeHealthToMax` | Jugador 1: `[0x1167EAC, 0x20, 0x1A08]`; Jugador 2: `[0x1167EAC, 0x24, 0x1A08]`; máximo en `+0x1A0C` | J1 540→1000/1000; J2 700/700; tras escribir daño 500, el tick restauró 1000 |
| BP ilimitados (`btiie89b`) | `FreezeValue` U32 → 9.999.999 | `[0x117D120, 0xE88]` (pRaidBase 0x2712E060 → 0x2712EEE8) | 757.969 → 9.999.999, relectura independiente |
| Oro ilimitado (`9qhqe2ql`) | `FreezeValue` U64 → 9.999.999 | `[0x117D120, 0xBA08]` (0x27139A68; alto en +0xBA0C) | 956.575 → 9.999.999, relectura independiente |

Salud nunca escribe si el valor actual es 0 (no resucita). El tick de ~60 ms reduce el riesgo de perder vida, pero un golpe letal entre dos ticks podría matar; no es un hook de daño.

### Retirados / no soportados en esta release

- **Puntos de Habilidad Ilimitados** (`7huorm9n`): el offset `pRaidBase+0xC1D8` provenía de una tabla pública como candidato y no se validó en la UI del juego. Se retiró del perfil; el valor candidato se restauró a 20 tras las pruebas.
- **Sin Recargar**, **Objetos ilimitados**, **Matar Rápido**: requieren hooks/parches de código x86 y `VirtualProtectEx`; no implementados. La tabla pública (Cielos/STN, FearlessRevolution) y las AOB verificadas están en `%TEMP%\crox_inspect\re2_research.md` del equipo de desarrollo.
- **Mega XP**: acumuladores sin sitio de escritura validado; no expuesto.
- **Otros 12 juegos**: sin perfil de memoria; todos sus toggles se bloquean honestamente.

## Pruebas ejecutadas

Entorno: Windows, Crox debug/release, `rerev2.exe` PID 20004 abierto por el usuario desde Steam, en pausa, sin módulos de Wand inyectados. Crox se conectó a ese proceso al pulsar Jugar.

1. Sin sesión: clic en Salud ilimitada → toast «pulsa Jugar para iniciar una sesión con motor real. El mod sigue OFF.» y estado 0/8 activos.
2. Jugar → «Motor real conectado: Resident Evil Revelations 2 · Steam v5.00 · x86 · PID 20004 · 3 mods con parche verificado en memoria». Resumen: «Motor real · PID 20004 · 0 parche(s) activo(s)».
3. Filtro «salud» → Salud ilimitada ON → estado 1/8, resumen 1 parche; sonda Python independiente: hp1 (1000,1000), hp2 (700,700).
4. Escritura de daño de prueba en HP de Jugador 1 (500) mientras el mod está activo: a +0,15 s y +0,30/0,45/0,60 s el valor vuelve a 1000. Demuestra reaplicación continua real.
5. Filtro «BP» → BP ilimitados ON → 757.969→9.999.999; resumen 2 parches; sonda: BP 9999999.
6. Filtro «Oro» → Oro ilimitado ON → 956.575→9.999.999; resumen 3 parches; sonda: Gold 9999999.
7. Filtro «Recargar» → Sin Recargar ON → permanece OFF; toast «Este mod todavía no tiene un parche de memoria verificado para tu versión del juego; NO se ha activado.»; estado 3/8 activos (en la prueba inicial con SP eran 4/8 antes de retirarlo).
8. Capturas: [crox-v1.5-motor-real.png](capturas/crox-v1.5-motor-real.png) (release instalada 1.5.0: «3 mods con parche verificado en memoria», motor real PID 20004 y Salud ilimitada ON; en esa validación final los valores ya estaban al máximo por las pruebas previas), [crox-v1.5-mapa-interactivo.png](capturas/crox-v1.5-mapa-interactivo.png).

**Efecto residual de las pruebas**: al ser pruebas reales sobre la partida abierta del usuario, su proceso de RE Revelations 2 quedó con Salud al máximo, BP y Oro en 9.999.999. El candidato de SP se restauró a 20. No se cerró el juego.

## Mapas interactivos (1.5)

`crates/crox-desktop/src/ui/maps.rs` se reescribió: zoom 100–400 % con rueda/botones, arrastre y restablecimiento, terreno procedural determinista por juego (bloques, plazas, río, caminos, etiquetas de zona), brújula, escala, lista con búsqueda por nombre/categoría/notas, atenuado de pines no coincidentes, botón Centrar y edición/creación/borrado de pines persistentes. Verificado a 1440×825: zoom 100→150 %, arrastre, búsqueda «lago» (2 de 3 coincidencias). El terreno es una representación procedural de Crox, no mapas originales de los juegos.

## Riesgos y uso responsable

- Usar solo en partida offline, con cuenta propia y bajo tu responsabilidad. Escribir memoria puede afectar el guardado o la sincronización de Steam Cloud.
- No usar en juegos multijugador con anti-cheat. Los offsets son específicos de la build x86 v5.00; Crox valida el tamaño de imagen, pero no garantiza compatibilidad con otras versiones.
- No se incluyen DLL, trainers empaquetados ni código propietario de Wand/WeMod. La procedencia de los nombres y metadatos de los controles está en [DATA_PROVENANCE.md](DATA_PROVENANCE.md).


## Reverificación 2026-12-31 (Crox 1.8.0, PID 548)
- `live_re2_hooks_install_and_rollback` volvió a pasar contra `rerev2.exe` PID 548 (Steam v5.00 x86): los 4 hooks se instalaron y verificaron bytes uno a uno, y cada uno se restauró a sus bytes originales; `active=0` al final. El proceso siguió Respondiendo con 66 hilos y ~334,6 MB. Sigue pendiente validar su efecto dentro del gameplay.
- Sonda de solo lectura para Mega XP en el menú principal: `pRaidBase2=[base+0x117ED54]=0x27270060`, `+0x4798=0`, `+0x479C=0`; `pRaidBase` y `pPlayers` también devuelven ceros en sus campos de raid. Los punteros existen, pero sin sesión Raid cargada no hay forma de verificar la semántica de los acumuladores de EXP; Mega XP permanece bloqueado y no se escribió nada.


## Nota 1.12.1 — Objetos ilimitados con tres hooks (2026-12-31)
- El mod `7ce0se0e` (Objetos ilimitados) instala ahora tres recetas auditadas de la misma tabla pública: `itemReadOnUse-c` RVA 0x5951AA (5 B), `skillChkZeroOnUse` RVA 0x2DEF3F (6 B: cmp [eax+0C],0 / je; devuelve el contador a 2 si no es -1) y `subWeaponWriteOnThrow` RVA 0x3152C8 (5 B: si [edi+5]==1 y eax<1 fuerza eax=1; luego ejecuta los bytes originales mov [edi+0C],eax / test eax,eax).
- `RE2_HOOKS` tiene 5 recetas (NoReload 0x313585; FastKill 0x42AFD3; y las 3 de Objetos). `recipes_for(mod_id)` devuelve el conjunto; `ActiveMod::Hooks(Vec<InstalledHook>)` instala en bloque y deshace todo si falla una receta. La sonda rellena revisa los tres sitios.
- Validación viva PID 25304 (RE2 v5.00): `live_hooks` ON/OFF de Objetos ilimitados con «3 hook(s) ... RVA 0x5951AA, 0x2DEF3F, 0x3152C8», rollback y bytes originales confirmados en los tres sitios; proceso Responding=True. Sin confirmación de efecto en partida de habilidades/subarmas.
