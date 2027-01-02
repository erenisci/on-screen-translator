; Windows remembers the icon of a shortcut and keeps showing the old one after
; an update. This tells it that icons have changed (SHCNE_ASSOCCHANGED, and
; SHCNF_FLUSH to wait until everybody has heard it).
!macro NSIS_HOOK_POSTINSTALL
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)'
!macroend
