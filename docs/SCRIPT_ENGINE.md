# Motor de scripts Lua de Crox (1.7)

Crox 1.7 integra un intérprete **Lua 5.4** propio mediante la librería MIT `mlua` con la característica `lua54` y `vendored`. No usa el intérprete de Wand/WeMod ni carga sus DLL: el motor y la API son nuestros.

## Dónde está

- `crates/crox-process/src/lua_engine.rs`: `LuaEngine` (sandbox, `eval`, `run_for_process`).
- `crates/crox-process/examples/run_script.rs`: ejecutor de línea de comandos.
- `scripts/`: ejemplos para RE Revelations 2 y una sonda de cabecera PE.
- `crates/crox-process/tests/live_lua.rs`: prueba manual contra proceso real.
- `crates/crox-process/src/hooks.rs`: hooks x86 nativos (ver más abajo).

## Sandbox

`LuaEngine::new()` elimina del entorno global: `os`, `io`, `package`, `debug`, `dofile`, `loadfile`, `load` y `require`. Los scripts no tienen acceso a ficheros, procesos, red ni a cargar código adicional. El tamaño máximo del texto es 256 KB.

**Límites honestos:** el sandbox restringe el entorno, pero en 1.7 todavía **no** hay límite de instrucciones ni interrupción por tiempo para bucles infinitos. Ejecuta solo scripts propios o de confianza.

## API `crox` (solo con `run_for_process`)

`run_for_process(pid, steam_app_id, source)` abre el proceso únicamente si existe un perfil verificado (hoy RE Revelations 2, Steam `287290`), comprueba el tamaño de imagen y, para RE2, el timestamp PE `0x5C9057AC`. Después expone:

| Función | Uso |
|---|---|
| `crox.base()` | Dirección base del módulo principal (RE2: `0x400000`). |
| `crox.read_u32(chain)` | Lee un entero de 32 bits. |
| `crox.write_u32(chain, valor)` | Escribe y relee para verificar la persistencia. |
| `crox.read_u64(chain)` / `crox.write_u64(chain, valor)` | Igual para 64 bits; rechaza valores negativos. |
| `crox.log(texto)` | Añade una línea al resultado (máx. 240 caracteres por llamada). |

`chain` es una tabla Lua de RVAs/offsets que representa una cadena de punteros de 32 bits: `[rvaRaiz, off1, off2, ...]`. Si solo tiene un elemento se lee `base + rva`. Si tiene varios, se lee el puntero raíz en `base + rvaRaiz` y se van sumando los offsets; un puntero intermedio nulo devuelve error (no se escribe nada).

### Ejemplo de solo lectura (RE2 en partida)

```lua
local hp = crox.read_u32({0x1167EAC, 0x20, 0x1A08})
local max = crox.read_u32({0x1167EAC, 0x20, 0x1A0C})
crox.log(string.format("Jugador 1: %d/%d", hp, max))
return hp
```

### Ejecutar desde la línea de comandos

```powershell
$env:CC = "C:\ruta\mingw64\bin\gcc.exe"
$env:AR = "C:\ruta\mingw64\bin\ar.exe"
cargo run -p crox-process --target x86_64-pc-windows-gnu --offline --example run_script -- <PID> 287290 scripts\re2_leer_estado.lua
```

En Windows con MinGW, Lua se compila desde el código vendored de `lua-src`, por lo que **CC y AR deben apuntar a gcc.exe y ar.exe de MinGW**. `build.ps1` ya configura ambas variables. En MSVC (CI de GitHub) se usa `cl.exe` automáticamente.

`scripts/sonda_base.lua` es una prueba de solo lectura que funciona incluso en el menú principal: devuelve `MZ=9460301` (dwords little-endian `4D 5A 90 00` = `0x00905A4D`) y `base=0x400000` si la lectura del proceso y el enlace Lua funcionan. Verificado contra un proceso real RE2 v5.00 (PID 548): `MZ=9460301 · log: base=0x400000`.

## Hooks x86 nativos (RE Revelations 2, Steam v5.00 x86)

`crates/crox-process/src/hooks.rs` implementa instalación y rollback transaccional de parches inline x86. Antes de tocar memoria exige que los bytes originales coincidan con el patrón esperado y una build PE verificada. Suspende los hilos mientras escribe, reubica la instrucción robada en un stub ejecutable, rellena con `E9 rel32` + NOP y verifica la escritura. Al desactivar restaura los bytes originales y libera el stub.

| Mod | ID | RVA | Bytes originales | Estrategia |
|---|---|---|---|---|
| Sin Recargar | `9qtu0axl` | `0x313585` | `89 47 0C 5F 5E` | Fuerza munición mínima 1 antes de devolver el cargador. |
| Objetos ilimitados | `7ce0se0e` | `0x5951AA` | `83 C4 04 84 C0` | Al consumir un objeto de cierto tipo mantiene la cantidad en 1. |
| Matar Rápido | `l79xdb9y` | `0x42AFD3` | `F3 0F 2C C0 01 43 04` | Sustituye el daño recibido por un valor alto válido si no es el jugador. |
| Puntos de Habilidad Ilimitados | `7huorm9n` | `0x605CFF` | `8B 80 EC 00 00 00` | Fuerza el campo de puntos a 99 al consultarlo. |

Junto con los tres parches de datos (Salud, BP, Oro) el perfil RE2 expone **7 de sus 8 controles**. `Mega XP` (`hrqefz6m`) queda fuera hasta validarlo; el candidato de Puntos de Habilidad de la tabla pública no se confirmó en la interfaz del juego.

### Qué está verificado y qué no

- **Probado en un proceso real de RE2 v5.00 (Steam)**: attach, instalación de los 4 hooks con bytes reescritos y verificados, desactivación con restauración byte a byte, y proceso sano tras el rollback. Prueba manual: `CROX_TEST_PID=<pid> cargo test -p crox-process --test live_hooks -- --ignored --nocapture`.
- **No probado todavía en gameplay** (partida cargada, disparar, recoger objetos, recibir daño): el efecto funcional de los 4 hooks en el juego sigue pendiente de validación. Salud, BP y Oro sí se validaron por lectura/escritura de memoria y congelación de Salud frente a daño simulado (ver `MEMORY_ENGINE.md`).
- **Otros 12 juegos**: sin perfiles ni hooks verificados en 1.7. La UI rechaza activar un mod sin parche verificado en lugar de fingir que funciona. El plan de investigación y las tablas públicas está en `TRAINERS_RESEARCH_1.6.md`.

## Integración con la interfaz

El motor Lua y los hooks son la base de ejecución para futuros scripts y mods. En 1.7 los scripts se ejecutan mediante el ejemplo CLI y las pruebas; la interfaz aún no incluye un editor/gestor de scripts ni un formato de mod Lua declarativo. No se ha copiado ni ejecutado ninguna DLL propietaria de Wand/WeMod.


## Consola Lua integrada (Crox 1.9.0)

Menú de perfil → Scripts Lua. Editor, ejemplos de sandbox y lectura de salud RE2, botón Ejecutar y salida coloreada. Con el motor conectado, `LuaEngine::run_for_process(pid, steam_app_id, fuente)` escribe/lee la memoria del perfil verificado; sin sesión, `LuaEngine::eval(fuente)` ejecuta solo Lua puro en el sandbox. Captura de validación: `docs/capturas/crox-v1.9-scripts-lua.png` (base=4194304 leída del PID 548 real). Consola endurecida en 1.9.1: hook cada 10 000 instrucciones con fecha límite (3000 ms por defecto, `CROX_LUA_TIMEOUT_MS`); un bucle infinito se detiene con error «tiempo limite excedido» y el motor queda reutilizable. El motor sigue limitado a RE Revelations 2 Steam 287290 v5.00 x86.
