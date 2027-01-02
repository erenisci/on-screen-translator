; Windows remembers the icon of a shortcut and keeps showing the old one after
; an update. This tells it that icons have changed (SHCNE_ASSOCCHANGED, and
; SHCNF_FLUSH to wait until everybody has heard it).
!macro NSIS_HOOK_POSTINSTALL
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)'
!macroend

; Called when the welcome page is left, right before the page that asks what to
; do with a version that is there. PreferUpdate stands in English.nsh, because
; the variable it sets is declared after this file.
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE PreferUpdate

; The box "Delete settings and logs too". Tauri deletes only the folders named
; after the identifier; ours is %APPDATA%\on-screen-translator.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current
    RmDir /r "$APPDATA\on-screen-translator"
  ${EndIf}
!macroend
