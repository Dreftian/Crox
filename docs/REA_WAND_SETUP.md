# Análisis REA de `Wand-Setup.exe` y del ASAR de Wand 12.82.0

## Muestra
- `dist/Wand-Setup.exe` — 174.936 bytes, SHA-256 `4D772ED236CB155D2DF14B840EF3443519130350DBEF91AF6780F996820C9FA3`, firma Authenticode de WeMod LLC.
- Artefacto suministrado por el usuario; no se modificó ni se redistribuye.
- REA CLI 7.1.0 (`rea doctor`, `rea inspect-artifact`, `rea inspect-managed-members`, `rea extract-artifact`). Ghidra/JDK no estaban disponibles; `rea analyze` nativo devolvió `provider_unavailable`.

## Resultado: el instalador es un arranque web (stub)
- Formato: PE x86 .NET (`dotnet-assembly`), ensamblado **Wand-Setup 11.0.0.0**, MVID `93d41daf-9181-4980-a496-6ceafe16628e`; 29 tipos, 89 métodos y 150 literales de cadena. Los nombres están ofuscados.
- Evidencia completa de REA: `C:\Users\Dreitz\.cache\rea\evidence\cbc4f1d648269bc3695fa46f1abb0d49e0068fb4d90990cfc42c6302db0fe2a0.json`.
- Cadenas relevantes: `https://api.wemod.com/client/download`, `{0}/client/setup?token={1}&lang={2}&dpi={3}&width={4}&height={5}&osVersion={6}&brand={7}`, `--silent`, `--no-reinstall`, `\\Wand\\Update.exe`, `handleInstallState/downloading/installing/failed`, `FileDownload`, `webBrowser`.
- Interfaz WinForms incrustada con WebBrowser (SHDocVw/IWebBrowser2) y recursos multi-idioma; no contiene el motor de mods, los trainers ni los mapas. El binario real (Wand 12.82.0) ya estaba instalado en `%LOCALAPPDATA%\Wand\app-12.82.0`.

## Extracción del paquete Electron
- `rea extract-artifact ...\app.asar --integrity-policy record-and-continue --output-root %TEMP%\crox_work_18\wand_asar_extracted --json` (exit 0). Sin esa política REA marca `artifact_integrity_mismatch` porque parte de las DLL nativas están fuera del ASAR y firmadas.
- Contenido extraído: 623 archivos JS, CSS (≈408 KB), 160 imágenes (99 WebP + 61 PNG), `static/strings/es-ES.json` y recursos de `trainerlib`.
- El chunk `app-8e68ec84…bundle.js` contiene textos de la página Pro; el motor visual de la página Pro se sirve como webview remoto. `app-6b873d0b…` es el diálogo de límite de tiempo y `app-8d7d0f87…` otro bloque i18n.

## Qué se reutilizó en Crox y con qué límites
- Crox 1.8 usa como referencia de disposición, tamaños y textos las capturas en vivo de Wand 12.82.0 guardadas durante la auditoría.
- Arte de la página Pro y tarjetas de Features: se incorporaron recursos ya empaquetados en la instalación local de Wand (caballero/águila, astronauta, campo de estrellas, cohete, viñetas de las tarjetas). Los archivos originales WebP se convirtieron a PNG/JPG para egui; el material de marca Wand no se usa para identificar a Crox (la cabecera muestra el logotipo CROX PRO propio).
- Portadas de Biblioteca: arte de CDN de Steam para los juegos instalados; Dota 2 usa la cabecera oficial de Steam y Aniimo una pieza gráfica propia al no existir cabecera pública de su ficha.
- No se copió el stub .NET, ni el servicio auxiliar, ni DLL/trainers propietarios de WeMod; el motor de memoria y los hooks de Crox son propios (Rust).

## Trazabilidad
- Capturas de referencia: `%TEMP%\crox_work_18\ref_*.png` (locales a la sesión de auditoría); capturas finales en `docs/capturas/crox-v1.8-*.png`.
- Scripts locales de análisis/captura: `%TEMP%\crox_work_18\`.
