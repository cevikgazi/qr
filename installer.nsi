; NSIS Installer Script for SVG QR Kod Oluşturucu
; Requires NSIS 3.x: https://nsis.sourceforge.io/

!define APP_NAME "SVG QR Kod Oluşturucu"
!define APP_VERSION "0.1.0"
!define APP_PUBLISHER "acb"
!define APP_EXE "qr.exe"
!define APP_INSTALL_DIR "$PROGRAMFILES64\${APP_NAME}"

; Include Modern UI
!include "MUI2.nsh"

; General Settings
Name "${APP_NAME}"
OutFile "QR-Generator-Setup-${APP_VERSION}.exe"
InstallDir "${APP_INSTALL_DIR}"
RequestExecutionLevel admin

; Interface Settings
!define MUI_ABORTWARNING
!define MUI_ICON "assets\icon.ico"
!define MUI_UNICON "assets\icon.ico"

; Pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Languages
!insertmacro MUI_LANGUAGE "Turkish"
!insertmacro MUI_LANGUAGE "English"

; Version Information
VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "FileDescription" "QR Kod Oluşturucu Installer"
VIAddVersionKey "FileVersion" "${APP_VERSION}"

; Installation Section
Section "Ana Program" SecMain
    SectionIn RO
    
    SetOutPath "$INSTDIR"
    
    ; Copy main executable
    File "target\x86_64-pc-windows-gnu\release\${APP_EXE}"
    
    ; Copy assets if they exist
    IfFileExists "assets\*.*" 0 +3
        SetOutPath "$INSTDIR\assets"
        File /r "assets\*.*"
    
    ; Copy README if exists
    SetOutPath "$INSTDIR"
    IfFileExists "README.md" 0 +2
        File "README.md"
    
    ; Create Start Menu shortcuts
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\Kaldır.lnk" "$INSTDIR\Uninstall.exe"
    
    ; Create Desktop shortcut
    CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"
    
    ; Write uninstaller
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    
    ; Write registry keys for Add/Remove Programs
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayName" "${APP_NAME}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "UninstallString" "$INSTDIR\Uninstall.exe"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "Publisher" "${APP_PUBLISHER}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayVersion" "${APP_VERSION}"
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "NoModify" 1
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "NoRepair" 1
SectionEnd

; Uninstallation Section
Section "Uninstall"
    ; Delete files
    Delete "$INSTDIR\${APP_EXE}"
    Delete "$INSTDIR\Uninstall.exe"
    Delete "$INSTDIR\README.md"
    
    ; Delete assets directory
    RMDir /r "$INSTDIR\assets"
    
    ; Delete shortcuts
    Delete "$DESKTOP\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\Kaldır.lnk"
    RMDir "$SMPROGRAMS\${APP_NAME}"
    
    ; Delete installation directory
    RMDir "$INSTDIR"
    
    ; Delete registry keys
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
SectionEnd

; Section Descriptions
LangString DESC_SecMain ${LANG_TURKISH} "Ana uygulama dosyaları"
LangString DESC_SecMain ${LANG_ENGLISH} "Main application files"

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
    !insertmacro MUI_DESCRIPTION_TEXT ${SecMain} $(DESC_SecMain)
!insertmacro MUI_FUNCTION_DESCRIPTION_END
