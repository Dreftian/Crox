# Compila Crox en Windows (GNU/MinGW sin Visual Studio) y opcionalmente genera instalador NSIS + ZIP portable
param([switch]$Release, [switch]$Installer, [switch]$Run)
$ErrorActionPreference = "Stop"
$version = "1.17.0"
$mingwBin = "C:\Users\Dreitz\Desktop\Projects\Reload\Codigo\.tools\mingw\mingw64\bin"
$makensis = "C:\Users\Dreitz\Desktop\Projects\Reload\Codigo\.tools\nsis\makensis.exe"
if (Test-Path $mingwBin) { $env:PATH = "$mingwBin;$env:PATH" }
# Lua 5.4 vendored (mlua) compila C con gcc/ar de MinGW; sin estas rutas absolutas falla con x86_64-w64-mingw32-ar.exe
$env:CC = Join-Path $mingwBin "gcc.exe"
$env:AR = Join-Path $mingwBin "ar.exe"
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
$argsList = @("build", "--target", "x86_64-pc-windows-gnu", "--offline")
if ($Release -or $Installer) { $argsList += "--release" }
& cargo @argsList
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$profile = if ($Release -or $Installer) { "release" } else { "debug" }
$exe = Join-Path $PSScriptRoot "target\x86_64-pc-windows-gnu\$profile\crox-desktop.exe"
Write-Host ">> EXE: $exe" -ForegroundColor Green
if ($Installer) {
    New-Item -ItemType Directory -Force -Path (Join-Path $PSScriptRoot "dist") | Out-Null
    & $makensis (Join-Path $PSScriptRoot "installer\crox.nsi")
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host ">> Instalador: dist\Crox-Setup-$version.exe" -ForegroundColor Cyan

    $stage = Join-Path $PSScriptRoot "dist\crox-portable-stage"
    if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
    New-Item -ItemType Directory -Force -Path (Join-Path $stage "docs\capturas") | Out-Null
    Copy-Item -LiteralPath $exe -Destination (Join-Path $stage "Crox.exe") -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "README.md") -Destination $stage -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "docs\WAND_ARCHITECTURE.md") -Destination (Join-Path $stage "docs") -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "docs\VISUAL_FIDELITY.md") -Destination (Join-Path $stage "docs") -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "docs\ARCHITECTURE.md") -Destination (Join-Path $stage "docs") -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "docs\DATA_PROVENANCE.md") -Destination (Join-Path $stage "docs") -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "docs\MEMORY_ENGINE.md") -Destination (Join-Path $stage "docs") -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "docs\TRAINERS_RESEARCH_1.6.md") -Destination (Join-Path $stage "docs") -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "docs\SCRIPT_ENGINE.md") -Destination (Join-Path $stage "docs") -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "docs\WEMOD_COMMUNITY_ROADMAP.md") -Destination (Join-Path $stage "docs") -Force
    $capturas = @(
        "crox-v1.6-splash.png",
        "crox-v1.6-home.png",
        "crox-v1.6-mapas.png",
        "crox-v1.6-mapa-explorador.png",
        "crox-v1.6-mejores-momentos.png",
        "crox-v1.6-pulse.png",
        "crox-v1.6-pro-hero.png",
        "crox-v1.6-pro-beneficios.png",
        "crox-v1.7-configuracion-general.png",
        "crox-v1.7-motor-hooks.png",
"crox-v1.8-biblioteca.png",
"crox-v1.8-biblioteca-sin-mods.png",
"crox-v1.8-pulse.png",
"crox-v1.8-mejores-momentos.png",
"crox-v1.8-pro-hero.png",
"crox-v1.10-info-mod.png",
"crox-v1.12-ficha-re2.png"
    )
    foreach ($cap in $capturas) {
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot "docs\capturas\$cap") -Destination (Join-Path $stage "docs\capturas") -Force
    }
    $zip = Join-Path $PSScriptRoot "dist\Crox-$version-portable-win64.zip"
    if (Test-Path $zip) { Remove-Item -LiteralPath $zip -Force }
    Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -CompressionLevel Optimal
    Remove-Item -Recurse -Force $stage
    Write-Host ">> Portátil: dist\Crox-$version-portable-win64.zip" -ForegroundColor Cyan
}
if ($Run) { Start-Process -FilePath $exe }
