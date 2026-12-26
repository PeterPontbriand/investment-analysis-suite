; Setup hooks. Tauri runs the WebView2 step before the files are copied. This hook runs after it and
; checks that a WebView2 Runtime is now registered, because the installer window cannot open without
; one and Windows then shows a message that gives the user no way forward.
!macro NSIS_HOOK_POSTINSTALL
  StrCpy $R8 ""
  ${If} ${RunningX64}
    ReadRegStr $R8 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${Else}
    ReadRegStr $R8 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $R8 == ""
    ReadRegStr $R8 HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $R8 == ""
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(webview2Missing)"
  ${EndIf}
!macroend
