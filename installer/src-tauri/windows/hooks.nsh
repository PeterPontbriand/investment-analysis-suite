; Setup hooks. Tauri's own WebView2 step runs before the files are copied, and it skips the install whenever
; the registry names a WebView2 Runtime. A registry entry can outlive the runtime's files: a Windows Sandbox
; made from a host that was updated since keeps an entry for a version whose files are gone. The installer
; window then fails to open. These hooks therefore check that the runtime's program file exists, run the
; bootstrapper that setup carries when it does not, and warn the user if the runtime is still unusable.

; Sets $R7 to "1" when the runtime that the registry names has its program file on disk, and to "" if not.
!macro IAS_CHECK_WEBVIEW2
  StrCpy $R7 ""
  StrCpy $R8 ""
  ${If} ${RunningX64}
    ReadRegStr $R8 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${Else}
    ReadRegStr $R8 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $R8 != ""
    ${If} ${FileExists} "$PROGRAMFILES32\Microsoft\EdgeWebView\Application\$R8\msedgewebview2.exe"
      StrCpy $R7 "1"
    ${EndIf}
  ${Else}
    ReadRegStr $R8 HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
    ${If} $R8 != ""
      ${If} ${FileExists} "$LOCALAPPDATA\Microsoft\EdgeWebView\Application\$R8\msedgewebview2.exe"
        StrCpy $R7 "1"
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend

; The program was named "Investment Analysis Suite Installer". These hooks leave one entry on the computer after an
; update: see src/moved.rs.
!define IAS_OLD_NAME "Investment Analysis Suite Installer"
Var IasOldFolder

!macro IAS_MOVE_FROM_OLD_NAME
  ${If} $IasOldFolder != ""
    ${If} $IasOldFolder != $INSTDIR
    ${AndIf} ${FileExists} "$IasOldFolder\${MAINBINARYNAME}.exe"
      ; An old program that updates itself starts the program at its old path, so a copy stays there for one start.
      CopyFiles /SILENT "$INSTDIR\${MAINBINARYNAME}.exe" "$IasOldFolder\${MAINBINARYNAME}.exe"
      FileOpen $R9 "$IasOldFolder\moved-to.txt" w
      FileWriteUTF16LE /BOM $R9 "$INSTDIR\${MAINBINARYNAME}.exe"
      FileClose $R9
      FileOpen $R9 "$INSTDIR\moved-from.txt" w
      FileWriteUTF16LE /BOM $R9 "$IasOldFolder"
      FileClose $R9
      Delete "$IasOldFolder\uv.exe"
      Delete "$IasOldFolder\uninstall.exe"
    ${EndIf}
    Delete "$SMPROGRAMS\${IAS_OLD_NAME}.lnk"
    Delete "$DESKTOP\${IAS_OLD_NAME}.lnk"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${IAS_OLD_NAME}"
    DeleteRegKey HKCU "${MANUKEY}\${IAS_OLD_NAME}"
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $IasOldFolder HKCU "${MANUKEY}\${IAS_OLD_NAME}" ""
  !insertmacro IAS_CHECK_WEBVIEW2
  ${If} $R7 == ""
    DetailPrint "$(installingWebview2)"
    Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
    File "/oname=$TEMP\MicrosoftEdgeWebview2Setup.exe" "${WEBVIEW2BOOTSTRAPPERPATH}"
    ExecWait '"$TEMP\MicrosoftEdgeWebview2Setup.exe" /silent /install' $R6
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro IAS_MOVE_FROM_OLD_NAME
  !insertmacro IAS_CHECK_WEBVIEW2
  ${If} $R7 == ""
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(webview2Missing)"
  ${EndIf}
!macroend

; Header text layout. The standard setup indents the subtitle under the title and lets both lines run to the
; edge of the window. This aligns the left edges of the two lines and ends them as far from the right edge as the
; header icon (windows/header.bmp) is from the left edge: 27 pixels. A window position is in client pixels.
Function IAHeaderLayout
  System::Alloc 16
  Pop $0
  GetDlgItem $1 $HWNDPARENT 1037
  GetDlgItem $2 $HWNDPARENT 1038
  System::Call 'user32::GetWindowRect(p $1, p $0)'
  System::Call 'user32::MapWindowPoints(p 0, p $HWNDPARENT, p $0, i 2)'
  System::Call '*$0(i .r3, i .r4, i .r5, i .r6)'
  System::Call 'user32::GetWindowRect(p $2, p $0)'
  System::Call 'user32::MapWindowPoints(p 0, p $HWNDPARENT, p $0, i 2)'
  System::Call '*$0(i .r7, i .r8, i .r9, i .r11)'
  System::Call 'user32::GetClientRect(p $HWNDPARENT, p $0)'
  System::Call '*$0(i, i, i .r12, i)'
  IntOp $R3 $R2 - 27
  IntOp $R4 $R3 - $3
  IntOp $R5 $6 - $4
  IntOp $R6 $R1 - $8
  System::Call 'user32::SetWindowPos(p $1, p 0, i $3, i $4, i $R4, i $R5, i 0x14)'
  System::Call 'user32::SetWindowPos(p $2, p 0, i $3, i $8, i $R4, i $R6, i 0x14)'
  System::Free $0
FunctionEnd

!define MUI_CUSTOMFUNCTION_GUIINIT IAHeaderLayout
