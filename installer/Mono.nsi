Unicode true
!ifndef APP_VERSION
  !define APP_VERSION "1.3.1"
!endif
!ifndef APP_ARCH
  !define APP_ARCH "x64"
!endif
!if "${APP_ARCH}" == "x86"
  Target x86-unicode
!else if "${APP_ARCH}" == "x64"
  Target amd64-unicode
!else
  !error "APP_ARCH must be x86 or x64"
!endif
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "FileFunc.nsh"

!ifndef APP_EXE
  !define APP_EXE "..\target\release\Mono.exe"
!endif
!ifndef PACKAGE_DIR
  !define PACKAGE_DIR "..\dist"
!endif
Name "Mono"
OutFile "${PACKAGE_DIR}\Mono-${APP_VERSION}-windows-${APP_ARCH}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Mono"
InstallDirRegKey HKCU "Software\Mono" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetDatablockOptimize on
ManifestDPIAware true
Icon "..\assets\mono.ico"
UninstallIcon "..\assets\mono.ico"
BrandingText "Mono by Priyanuj Das"
VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "Mono"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "FileDescription" "Mono Installer"
VIAddVersionKey "FileVersion" "${APP_VERSION}.0"
VIAddVersionKey "CompanyName" "Priyanuj Das"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 Priyanuj Das"

!define MUI_ABORTWARNING
!define MUI_ICON "..\assets\mono.ico"
!define MUI_UNICON "..\assets\mono.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Mono.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!define MUI_FINISHPAGE_RUN_TEXT "Run Mono"
!define MUI_WELCOMEPAGE_TITLE "Welcome to Mono Setup"
!define MUI_WELCOMEPAGE_TEXT "Minimalist focus timer, alarm clock, and weekly schedules.$\r$\n$\r$\nInstalls to current user profile without requiring additional runtimes."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

!macro RunningCheck Prefix
Function ${Prefix}CheckRunning
  System::Call 'kernel32::OpenMutexW(i 0x100000, i 0, w "Local\Mono.Native.SingleInstance.v1") p.r0'
  StrCmp $0 0 available
  System::Call 'kernel32::CloseHandle(p r0)'
  MessageBox MB_OK|MB_ICONINFORMATION "Please exit Mono from the system tray before running setup or uninstall." /SD IDOK
  Abort
  available:
FunctionEnd
!macroend
!insertmacro RunningCheck ""
!insertmacro RunningCheck "un."

Function .onInit
!if "${APP_ARCH}" == "x64"
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "This installer requires 64-bit Windows. For 32-bit systems, please download the x86 installer." /SD IDOK
    Abort
  ${EndIf}
!endif
  ${IfNot} ${AtLeastWin7}
    MessageBox MB_OK|MB_ICONSTOP "Mono requires Windows 7 SP1 or newer." /SD IDOK
    Abort
  ${EndIf}
  ${If} ${IsWin7}
  ${AndIfNot} ${AtLeastServicePack} 1
    MessageBox MB_OK|MB_ICONSTOP "Please install Windows 7 Service Pack 1." /SD IDOK
    Abort
  ${EndIf}
  SetShellVarContext current
  ${If} ${RunningX64}
    SetRegView 64
  ${Else}
    SetRegView 32
  ${EndIf}
FunctionEnd

Function un.onInit
  SetShellVarContext current
  ${If} ${RunningX64}
    SetRegView 64
  ${Else}
    SetRegView 32
  ${EndIf}
  Call un.CheckRunning
FunctionEnd

Section "Mono" Main
  SectionIn RO
  Call CheckRunning
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File /oname=Mono.exe "${APP_EXE}"
  ; Clean install of Mono
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Mono"
  StrCmp $0 "" startup_unchanged
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Mono" '$\"$INSTDIR\Mono.exe$\" --startup'
  startup_unchanged:
  File /oname=LICENSE.txt "..\LICENSE"
  File "..\NOTICE.txt"
  SetOutPath "$INSTDIR\licenses"
  File "..\licenses\Apache-2.0.txt"
  File "..\licenses\NSIS.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Mono" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono" "DisplayName" "Mono"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono" "Publisher" "Priyanuj Das"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono" "DisplayIcon" "$INSTDIR\Mono.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono" "EstimatedSize" $0
  CreateShortcut "$SMPROGRAMS\Mono.lnk" "$INSTDIR\Mono.exe"
SectionEnd

Section "Desktop Shortcut" Desktop
  CreateShortcut "$DESKTOP\Mono.lnk" "$INSTDIR\Mono.exe"
SectionEnd

Section "Uninstall"
  Call un.CheckRunning
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Mono"
  StrLen $1 '"$INSTDIR\Mono.exe"'
  StrCpy $2 $0 $1
  StrCmp $2 '"$INSTDIR\Mono.exe"' 0 +2
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Mono"
  Delete "$INSTDIR\Mono.exe"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\NOTICE.txt"
  Delete "$INSTDIR\licenses\Apache-2.0.txt"
  Delete "$INSTDIR\licenses\NSIS.txt"
  RMDir "$INSTDIR\licenses"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Mono.lnk"
  Delete "$DESKTOP\Mono.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mono"
  DeleteRegKey HKCU "Software\Mono"
  ; Reminder data and custom audio remain in AppData for a future reinstall.
SectionEnd
