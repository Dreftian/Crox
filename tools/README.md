# Herramientas de arte y empaquetado

`tools/` conserva los scripts de **procedencia** usados para preparar el arte oficial embebido en `assets/embedded` (Crox 1.1–1.3). No son necesarios para compilar: el binario compila offline con los recursos ya incrustados. El empaquetado y la compilación viven en `../build.ps1` e `../installer/crox.nsi`.

| Script | Qué hace |
|---|---|
| `fetch_steam_art.py` | Descarga cabeceras/cápsulas oficiales de Steam para los appids de la biblioteca, héroes, populares y recientes a una carpeta de trabajo `assets/covers/`. |
| `fetch_detail_art.py` | Descarga fondos `library_hero` y portadas de los 13 juegos curados a `assets/covers/`. |
| `build_art.py` | Recorta y redimensiona el arte fuente a los JPG de `assets/embedded/` (`<appid>.jpg`, iconos, héroes). |
| `process_hero_art.py` | Genera los tres héroes finales 884×496 (Phantom Blade Zero con rótulo serif, Cyberpunk con logotipo oficial sobre captura nocturna, Dawn of War IV), iconos 84×84 e iconos de sidebar. En 1.2/1.3 se complementó con descarga de portadas 3:4 (`fetch_covers.py`) y capturas de destacados (fragmentos registrados en el historial de trabajo; los resultados finales están en `assets/embedded/`). |

## Notas de uso

- Los scripts llevan rutas absolutas de esta máquina (`C:\Users\Dreitz\Desktop\Projects\Crox\...`) y el Python portable con Pillow del entorno DSH; si se trasladan a otra máquina hay que ajustar esas rutas. Se conservan como documentación reproducible, no como dependencia del build.
- `assets/covers/` era la carpeta de trabajo con descargas crudas (~15 MB, 103 archivos). Se eliminó en la limpieza de 1.3.0; `fetch_*.py` y `build_art.py` la recrean si se necesita regenerar arte. El build (`cargo`/`build.ps1`) nunca la usa.
- El arte 1.2/1.3 (portadas `cover_*.jpg`, fondos `detail_*.jpg`, `highlight_0..3.jpg`, `logo_crox.png`) se preparó con scripts temporales de la misma naturaleza; su salida final está incrustada y catalogada en [`../assets/README.md`](../assets/README.md).
- Para compilar, empaquetar y probar usa las instrucciones de [`../README.md`](../README.md): `powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1 -Installer`.
