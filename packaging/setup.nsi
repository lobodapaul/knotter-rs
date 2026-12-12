Target amd64-unicode
Unicode true
Name "Knotter RS"
OutFile "..\dist\Knotter-RS-0.2.0-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\Knotter RS"
InstallDirRegKey HKCU "Software\KnotterRS" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define MUI_ICON "..\assets\knotter.ico"
!define MUI_UNICON "..\assets\knotter.ico"
VIProductVersion "0.2.0.0"
VIAddVersionKey "ProductName" "Knotter RS"
VIAddVersionKey "ProductVersion" "0.2.0"
VIAddVersionKey "CompanyName" "Paul Loboda"
VIAddVersionKey "FileDescription" "Knotter RS installer"
VIAddVersionKey "FileVersion" "0.2.0"
VIAddVersionKey "LegalCopyright" "GPL-3.0-or-later. Based on Knotter by Mattia Basaglia."
!include "MUI2.nsh"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\knotter-rs.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\KnotterRS"
Section "Knotter RS"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "..\target\x86_64-pc-windows-gnu\release\knotter-rs.exe"
  File /oname=Guide.txt "..\README.md"
  File /oname=License.txt "..\COPYING"
  File /oname=Authors.txt "..\AUTHORS"
  File "..\THIRD-PARTY.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Knotter RS.lnk" "$INSTDIR\knotter-rs.exe"
  WriteRegStr HKCU "Software\KnotterRS" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "Knotter RS"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "Paul Loboda"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "0.2.0"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\knotter-rs.exe"
  WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
  WriteRegStr HKCU "Software\Classes\KnotterRS.Document" "" "Knotter project"
  WriteRegStr HKCU "Software\Classes\KnotterRS.Document\DefaultIcon" "" "$INSTDIR\knotter-rs.exe,0"
  WriteRegStr HKCU "Software\Classes\KnotterRS.Document\shell\open\command" "" '"$INSTDIR\knotter-rs.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\.knot\OpenWithProgids" "KnotterRS.Document" ""
SectionEnd
Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\Knotter RS.lnk"
  Delete "$INSTDIR\knotter-rs.exe"
  Delete "$INSTDIR\Guide.txt"
  Delete "$INSTDIR\License.txt"
  Delete "$INSTDIR\Authors.txt"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegValue HKCU "Software\Classes\.knot\OpenWithProgids" "KnotterRS.Document"
  DeleteRegKey HKCU "Software\Classes\KnotterRS.Document"
  DeleteRegKey HKCU "${UNKEY}"
  DeleteRegKey HKCU "Software\KnotterRS"
SectionEnd
