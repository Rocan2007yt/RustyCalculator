; RustyCalculator per-user installer, generated with NSIS 3.13 (zlib/libpng).
; The paid/code-signing-independent Setup.exe is intentionally unsigned.
Unicode true
SetCompressor /SOLID zlib
!include "MUI2.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"
!include "WordFunc.nsh"

!define APP_NAME "RustyCalculator"
!define APP_KEY "Software\ROCANSTUDIO\RustyCalculator"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\io.github.rocan2007yt.rustycalculator"

Name "${APP_NAME} ${APP_VERSION}"
OutFile "${OUTPUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\RustyCalculator"
RequestExecutionLevel user
Icon "${ICON_FILE}"
UninstallIcon "${ICON_FILE}"
VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey /LANG=1033 "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=1033 "FileDescription" "RustyCalculator Setup"
VIAddVersionKey /LANG=1033 "CompanyName" "ROCANSTUDIO"
VIAddVersionKey /LANG=1033 "ProductVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=1033 "FileVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "ROCANSTUDIO"

!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Spanish"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "RustyCalculator requiere Windows de 64 bits."
    Abort
  ${EndIf}
  SetRegView 64
  SetShellVarContext current
  ; Use the existing install directory for upgrades, unless /D overrides it.
  ${If} $INSTDIR == "$LOCALAPPDATA\Programs\RustyCalculator"
    ReadRegStr $0 HKCU "${APP_KEY}" "InstallDir"
    ${If} $0 != ""
      StrCpy $INSTDIR $0
    ${EndIf}
  ${EndIf}
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "DisplayVersion"
  ${If} $0 != ""
    ${VersionCompare} "$0" "${APP_VERSION}" $1
    ${If} $1 == 1
      MessageBox MB_ICONSTOP "Ya hay una versión más reciente de RustyCalculator instalada."
      Abort
    ${EndIf}
  ${EndIf}
FunctionEnd

Section "RustyCalculator" SecApp
  SetRegView 64
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "${PAYLOAD_DIR}\rustycalculator.exe"
  File "${PAYLOAD_DIR}\README.md"
  File "${PAYLOAD_DIR}\LICENSE"
  File "${PAYLOAD_DIR}\NSIS-LICENSE.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\RustyCalculator"
  CreateShortcut "$SMPROGRAMS\RustyCalculator\RustyCalculator.lnk" "$INSTDIR\rustycalculator.exe"
  CreateShortcut "$SMPROGRAMS\RustyCalculator\Desinstalar.lnk" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${APP_KEY}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "RustyCalculator"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "ROCANSTUDIO"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\rustycalculator.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '$\"$INSTDIR\Uninstall.exe$\" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Function un.onInit
  SetRegView 64
  SetShellVarContext current
FunctionEnd

Section "Uninstall"
  SetRegView 64
  SetShellVarContext current
  ; Delete only files installed by this script; preserve user-owned data.
  Delete "$INSTDIR\rustycalculator.exe"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NSIS-LICENSE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\RustyCalculator\RustyCalculator.lnk"
  Delete "$SMPROGRAMS\RustyCalculator\Desinstalar.lnk"
  RMDir "$SMPROGRAMS\RustyCalculator"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${APP_KEY}"
SectionEnd
