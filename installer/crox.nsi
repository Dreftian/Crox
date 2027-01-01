!include "MUI2.nsh"
!include "LogicLib.nsh"

!define APP_NAME "Crox"
!define APP_VERSION "1.17.0"
!define APP_PUBLISHER "Dreitz"
!define APP_EXE "Crox.exe"
!define APP_UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"

Name "${APP_NAME} ${APP_VERSION}"
OutFile "..\dist\Crox-Setup-${APP_VERSION}.exe"
InstallDir "$LOCALAPPDATA\${APP_NAME}"
InstallDirRegKey HKCU "Software\${APP_NAME}" "InstallDir"
RequestExecutionLevel user
Unicode true
SetCompressor /SOLID lzma

!define MUI_ICON "..\assets\crox.ico"
!define MUI_UNICON "..\assets\crox.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Iniciar Crox ahora"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "English"

Section "Crox" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"

  ; Cerrar instancia previa si estuviera abierta
  ExecWait 'taskkill /F /IM ${APP_EXE}'

  ; Retirar capturas heredadas al actualizar sobre una instalación anterior
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-descubre.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-busqueda.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-menu-perfil.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-configuracion-general.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-configuracion-personalizacion.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-configuracion-accesibilidad.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-ficha-juego.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-ficha-compacta-480.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-compacto-480.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-1024.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-1600.png"
  Delete "$INSTDIR\docs\capturas\crox-v2-home.png"
  Delete "$INSTDIR\docs\capturas\comparacion-wand-crox.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-configuracion-general.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-configuracion-notificaciones.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-configuracion-personalizacion.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-ficha-juego.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-home.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-mapa-juego.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-menu-perfil.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-descubre.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-busqueda.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-menu-perfil.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-configuracion-general.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-configuracion-personalizacion.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-configuracion-accesibilidad.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-ficha-juego.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-ficha-compacta-480.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-compacto-480.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-1024.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-1600.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-home.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-home-descubre.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-busqueda.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-menu-perfil.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-configuracion-general.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-configuracion-personalizacion.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-configuracion-accesibilidad.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-ficha-juego.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-pro-hero.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-pro-beneficios.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-pro-activo.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-ficha-compacta-480.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-home-compacto-480.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-home-1024.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-home-1600.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.5-motor-real.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.5-mapa-interactivo.png"

  File /oname=${APP_EXE} "..\target\x86_64-pc-windows-gnu\release\crox-desktop.exe"
  File "..\assets\crox.ico"
  File "..\README.md"

  SetOutPath "$INSTDIR\docs"
  File "..\docs\MEMORY_ENGINE.md"
  File "..\docs\TRAINERS_RESEARCH_1.6.md"
File "..\docs\SCRIPT_ENGINE.md"
File "..\docs\WAND_ARCHITECTURE.md"
  File "..\docs\VISUAL_FIDELITY.md"
  File "..\docs\ARCHITECTURE.md"
  File "..\docs\DATA_PROVENANCE.md"
  File "..\docs\WEMOD_COMMUNITY_ROADMAP.md"

  SetOutPath "$INSTDIR\docs\capturas"
  File "..\docs\capturas\crox-v1.6-splash.png"
  File "..\docs\capturas\crox-v1.6-home.png"
  File "..\docs\capturas\crox-v1.6-mapas.png"
  File "..\docs\capturas\crox-v1.6-mapa-explorador.png"
  File "..\docs\capturas\crox-v1.6-mejores-momentos.png"
  File "..\docs\capturas\crox-v1.6-pulse.png"
  File "..\docs\capturas\crox-v1.6-pro-hero.png"
  File "..\docs\capturas\crox-v1.6-pro-beneficios.png"
File "..\docs\capturas\crox-v1.7-configuracion-general.png"
File "..\docs\capturas\crox-v1.7-motor-hooks.png"
  File "..\\docs\\capturas\\crox-v1.8-biblioteca.png"
  File "..\\docs\\capturas\\crox-v1.8-biblioteca-sin-mods.png"
  File "..\\docs\\capturas\\crox-v1.8-pulse.png"
  File "..\\docs\\capturas\\crox-v1.8-mejores-momentos.png"
  File "..\\docs\\capturas\\crox-v1.8-pro-hero.png"
  File "..\\docs\\capturas\\crox-v1.12-ficha-re2.png"

  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Accesos directos (Menu Inicio y Escritorio)
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\crox.ico" 0
  CreateShortcut "$SMPROGRAMS\${APP_NAME}\Desinstalar ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\crox.ico" 0
  CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\crox.ico" 0

  ; Protocolo URI crox://
  WriteRegStr HKCU "Software\Classes\crox" "" "URL:Crox Protocol"
  WriteRegStr HKCU "Software\Classes\crox" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\crox\DefaultIcon" "" "$INSTDIR\crox.ico,0"
  WriteRegStr HKCU "Software\Classes\crox\shell\open\command" "" '"$INSTDIR\${APP_EXE}" "%1"'

  ; Registro en Aplicaciones instaladas de Windows (sin UAC)
  WriteRegStr HKCU "Software\${APP_NAME}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${APP_UNINST_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${APP_UNINST_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${APP_UNINST_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${APP_UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${APP_UNINST_KEY}" "DisplayIcon" "$INSTDIR\crox.ico"
  WriteRegStr HKCU "${APP_UNINST_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${APP_UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${APP_UNINST_KEY}" "NoRepair" 1
  WriteRegDWORD HKCU "${APP_UNINST_KEY}" "EstimatedSize" 9000
SectionEnd

Section "Uninstall"
  ExecWait 'taskkill /F /IM ${APP_EXE}'
  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Desinstalar ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\crox.ico"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\docs\MEMORY_ENGINE.md"
  Delete "$INSTDIR\docs\TRAINERS_RESEARCH_1.6.md"
Delete "$INSTDIR\docs\SCRIPT_ENGINE.md"
  Delete "$INSTDIR\docs\capturas\crox-v1.6-splash.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.6-home.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.6-mapas.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.6-mapa-explorador.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.6-mejores-momentos.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.6-pulse.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.6-pro-hero.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.6-pro-beneficios.png"
Delete "$INSTDIR\docs\capturas\crox-v1.7-configuracion-general.png"
Delete "$INSTDIR\docs\capturas\crox-v1.7-motor-hooks.png"
Delete "$INSTDIR\docs\capturas\crox-v1.5-motor-real.png"
Delete "$INSTDIR\docs\capturas\crox-v1.5-mapa-interactivo.png"
Delete "$INSTDIR\docs\WAND_ARCHITECTURE.md"
  Delete "$INSTDIR\docs\VISUAL_FIDELITY.md"
  Delete "$INSTDIR\docs\ARCHITECTURE.md"
  Delete "$INSTDIR\docs\DATA_PROVENANCE.md"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-descubre.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-busqueda.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-menu-perfil.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-configuracion-general.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-configuracion-personalizacion.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-configuracion-accesibilidad.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-ficha-juego.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-ficha-compacta-480.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-compacto-480.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-1024.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.3-home-1600.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.1-home.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-configuracion-general.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-configuracion-notificaciones.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-configuracion-personalizacion.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-ficha-juego.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-home.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-mapa-juego.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.2-menu-perfil.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-home.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-home-descubre.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-busqueda.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-menu-perfil.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-configuracion-general.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-configuracion-personalizacion.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-configuracion-accesibilidad.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-ficha-juego.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-pro-hero.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-pro-beneficios.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-pro-activo.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-ficha-compacta-480.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-home-compacto-480.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-home-1024.png"
  Delete "$INSTDIR\docs\capturas\crox-v1.4-home-1600.png"
  RMDir "$INSTDIR\docs\capturas"
  RMDir "$INSTDIR\docs"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Classes\crox"
  DeleteRegKey HKCU "Software\${APP_NAME}"
  DeleteRegKey HKCU "${APP_UNINST_KEY}"
SectionEnd
