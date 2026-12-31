# Backend, servicio auxiliar y servidores de Wand 12.82.0 (REA) → Crox 1.15.0

Informe basado en análisis estático de lectura con **REA 7.1.0** (`rea inspect-managed-artifact` / `inspect-managed-members`) y escaneo de bundles extraídos de `%LOCALAPPDATA%\Wand\app-12.82.0`. **No se extrajeron credenciales, tokens, cookies ni pagos, ni se atacaron servidores remotos.**

## 1. Evidencia REA verificada

| Artefacto | Tamaño | SHA-256 | Tipo | Evidence ID REA |
|---|---:|---|---|---|
| `WandAuxiliaryService.exe` | 1.178.696 B | `1755e5306e3d28f6b92106c7b99abf36575f807862a89e4ba9fef738edda53fc` | PE32 .NET 4.x IL-only AnyCPU (`764` tipos, `5.190` métodos, `99` `ImplMap`) | `ev_5bc30a78dafdf26405730a0e60986ff432512d1bdb8ddf9fd83e914757d9eb55` |
| `GameLauncher.exe` | 23.864 B | `13bde801ad516d072efd52d8687c7717303c70ba1d9f6125073765a0e32c3e1f` | PE32 .NET 4.x IL-only AnyCPU (`6` tipos, `26` métodos) | `ev_f25d139228a0a172dea508acf167076abf0143412432d8e9bca3066ca45bb868` |

Módulos nativos adjuntos observados en `app.asar.unpacked/static/unpacked/`:
- `trainerlib/`: `TrainerHost_x64/x86.exe`, `TrainerLib_x64/x86.dll`, `CELib_x64/x86.dll`, `tophat_service_x64/x86.dll`, `LuaExecutorPlugin_x64.dll`, `CodeDecompilerPlugin_x64.dll`, `ContractRuntimePlugin_x64/x86.dll`, `InputCapturePlugin_x64/x86.dll`, `OverlayPlugin_x64/x86.dll`, `UnityCodeReaderPlugin_x64.dll`.
- `overlay/`: `overlay_addon.node`, `overlay_game.dll`, `overlay_game_x64.dll`.
- `capture/`: OBS 31 + FFmpeg 61 (`obs.dll`, `avcodec-61.dll`, `ffmpeg.exe`, `capture_addon.node`).

## 2. Arquitectura local de Wand vs implementación propia en Crox 1.15.0

| Componente de Wand 12.82.0 | Implementación limpia en Crox 1.15.0 (100 % Rust) | Estado |
|---|---|---|
| `%APPDATA%\Wand\service-ports.json` (`wand_desktop`) | `%APPDATA%\Crox\service-ports.json` (`crox_desktop`, puerto efímero en `127.0.0.1`, limpieza automática en `Drop`) | **Implementado** |
| Host-server local + puente RPC `Tophat` (`Heartbeat`, `ExecuteCommand`) | `local_backend.rs`: servidor HTTP/JSON loopback siempre activo con `/v3/ping`, `/v3/runtime/status`, `/api/routes` | **Implementado** |
| `WandAuxiliaryService.exe` (hardware, memoria, AV) | `crox-process::sysprobe` (`HardwareProbe`, `GetSystemInfo`, `GlobalMemoryStatusEx`, `GetTickCount64`, `detect_installed_av_products`) | **Implementado** |
| Collector OTLP local (`127.0.0.1:4318/v1/{traces,metrics,logs}`) | Sink OTLP local en `local_backend.rs` (`POST /v1/traces`, `/v1/metrics`, `/v1/logs` con contadores en memoria y **cero** envío externo) | **Implementado** |
| 261 constantes IPC `ACTION_*` / `EVENT_*` | Acciones internas tipadas en Rust (`CroxApp`) + catálogo REST autodescriptivo en `GET /api/routes` | **Parcial (local)** |
| Control remoto móvil (Pusher/API en nube) | `remote_server.rs` (servidor HTTP LAN bajo demanda con PIN de 6 dígitos) | **Implementado (LAN)** |
| Motor nativo `TrainerHost` / `CELib` / `LuaExecutor` | `crox-process` (`runtime.rs`, `hooks.rs` x86 propios en RE2 v5.00, `lua_engine.rs` Lua 5.4 con sandbox y timeout 3 s) | **Parcial (RE2 x86)** |
| WebSocket local de mapas (`127.0.0.1:9091/ws`) | No implementado (los pines se guardan atómicamente en `state.json`) | Pendiente |
| Nube `api.wemod.com`, `hub.wand.com`, `mist.wand.com`, `labs.wand.com`, `wss://realtime.wand.com` | **No replicado a propósito** (sin backend remoto, cuentas, pagos, CDN de vídeos ni telemetría externa) | Fuera de alcance |

## 3. Rutas `/v3/...` descubiertas en Wand y cobertura local en Crox

Principales dominios observados estáticamente en 438 bundles JS (`vendor*` excluidos): `api.wemod.com`, `hub.wand.com`, `mist.wand.com`, `labs.wand.com`, `api-cdn.wemod.com`, `storage-cdn.wemod.com`, `media.wemod.com`, `realtime.wand.com` (`wss://`), `wemod.featurebase.app`, `api2.amplitude.com`.

Rutas locales **implementadas en `Crox 1.15.0`** (todas en `http://127.0.0.1:<puerto>`, descubrible en `%APPDATA%\Crox\service-ports.json`):
- `GET /v3/ping` · `GET /api/health` · `GET /api/routes`
- `GET /v3/system/probe` · `GET /api/hardware`
- `GET /v3/account` · `GET /v3/account/followed_games`
- `GET /v3/games` · `GET /v3/analytics/library_snapshot` · `GET /v3/games/:id/trainer`
- `GET /v3/game-sessions` · `GET /v3/analytics/game_sessions/user_stats`
- `GET /v3/user/videos` · `GET /v3/boost` · `GET /v3/game_maps`
- `GET /v3/features` · `GET /v3/notification-feed` · `GET /v3/runtime/status`
- `POST /v1/traces` · `POST /v1/metrics` · `POST /v1/logs` (sink OTLP local sin salida externa)

Rutas de Wand **no implementadas** (dependen de infraestructura privada en la nube): `/v3/auth/*`, `/v3/account/{email,password,subscription,invoice,billing_portal}`, `/v3/trainer_artifact/:id`, `/v3/user/videos/processing`, `/v3/app/minidumps/signed_upload_url`, `/v3/rewarded_ads/*`, `/v3/gamify/lootboxes`, `/v3/assistant/session`, `/auth/pusher`, `/auth/realtime`.