; RunHarvester Node per-user installer (no admin rights, no service).
;
;   makensis /DVERSION=0.2.0 /DDIST=..\..\target\release packaging\windows\installer.nsi
;
; The self-updater runs the result as `installer.exe /S [/RELAUNCH]` (rh-node-update: WINDOWS_SILENT_INSTALL_FLAG,
; WINDOWS_RELAUNCH_FLAG) and exits right after starting it, so the install waits for the old files to unlock.
;
; Saved as UTF-8 with a byte order mark, which makensis needs to read the "ó" of the publisher; `Unicode true` keeps it
; in the installer's strings and the registry.

Unicode true
SetCompressor /SOLID lzma

!include "LogicLib.nsh"
!include "FileFunc.nsh"

!ifndef VERSION
  !error "Pass /DVERSION=x.y.z"
!endif
!ifndef DIST
  !define DIST "..\..\target\release"
!endif

!define APP_NAME "RunHarvester Node"
!define PUBLISHER "Isentró Kft."
!define APP_EXE "rh-node-app.exe"
!define CLI_EXE "rh-node.exe"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\RunHarvesterNode"
; Same value name the app's autostart (auto-launch crate, CurrentUser mode) writes.
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define UNLOCK_ATTEMPTS 30
!define UNLOCK_WAIT_MS 1000

Name "${APP_NAME}"
Icon "..\..\assets\runharvester-node.ico"
UninstallIcon "..\..\assets\runharvester-node.ico"
OutFile "RunHarvester-Node-${VERSION}-windows-x86_64.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\${APP_NAME}"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "${PUBLISHER}"
VIAddVersionKey "FileDescription" "${APP_NAME} installer"
VIAddVersionKey "LegalCopyright" "Copyright (C) 2026 ${PUBLISHER}. GPL-3.0-or-later."

; Shown before anything is installed: what the app sends where (SignPath Foundation conditions, docs/CODE_SIGNING_POLICY.md).
PageEx license
  LicenseText "Privacy notice: what RunHarvester Node sends and where." "Next >"
  LicenseData "privacy.txt"
PageExEnd
Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Install"
  SetOutPath "$INSTDIR"

  ; The running build exits after starting this installer; wait until its executables can be removed.
  ${For} $0 1 ${UNLOCK_ATTEMPTS}
    ClearErrors
    Delete "$INSTDIR\${APP_EXE}"
    Delete "$INSTDIR\${CLI_EXE}"
    ${IfNot} ${Errors}
      ${Break}
    ${EndIf}
    Sleep ${UNLOCK_WAIT_MS}
  ${Next}

  File "${DIST}\${APP_EXE}"
  File "${DIST}\${CLI_EXE}"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateShortcut "$SMPROGRAMS\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1

  ; Interactive installs start the app; silent ones only when the updater asks with /RELAUNCH.
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/RELAUNCH" $R1
  ${If} ${Errors}
    ${IfNot} ${Silent}
      Exec '"$INSTDIR\${APP_EXE}"'
    ${EndIf}
  ${Else}
    Exec '"$INSTDIR\${APP_EXE}"'
  ${EndIf}
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\${CLI_EXE}"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP_NAME}.lnk"
  DeleteRegValue HKCU "${RUN_KEY}" "${APP_NAME}"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  ; Settings, counters and the secret file in %LOCALAPPDATA%\runharvester stay; sign out first to revoke the device.
SectionEnd
