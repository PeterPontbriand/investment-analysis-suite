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

!macro NSIS_HOOK_PREINSTALL
  !insertmacro IAS_CHECK_WEBVIEW2
  ${If} $R7 == ""
    DetailPrint "$(installingWebview2)"
    Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
    File "/oname=$TEMP\MicrosoftEdgeWebview2Setup.exe" "${WEBVIEW2BOOTSTRAPPERPATH}"
    ExecWait '"$TEMP\MicrosoftEdgeWebview2Setup.exe" /silent /install' $R6
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro IAS_CHECK_WEBVIEW2
  ${If} $R7 == ""
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(webview2Missing)"
  ${EndIf}
!macroend
