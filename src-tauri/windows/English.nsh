LangString addOrReinstall ${LANG_ENGLISH} "Repair: put the app files in place again, your settings stay"
LangString alreadyInstalled ${LANG_ENGLISH} "${PRODUCTNAME} is already installed"
LangString alreadyInstalledLong ${LANG_ENGLISH} "Version ${VERSION} is on this computer."
LangString appRunning ${LANG_ENGLISH} "{{product_name}} is still running. Right-click its icon beside the clock, choose Quit, then try again."
LangString appRunningOkKill ${LANG_ENGLISH} "{{product_name}} is running.$\nOK closes it and goes on. Cancel stops here."
LangString chooseMaintenanceOption ${LANG_ENGLISH} "Repair it or remove it."
LangString choowHowToInstall ${LANG_ENGLISH} "Choose what happens to the installed version."
LangString createDesktop ${LANG_ENGLISH} "Put an icon on the desktop"
LangString dontUninstall ${LANG_ENGLISH} "Update (recommended): your settings stay"
LangString dontUninstallDowngrade ${LANG_ENGLISH} "Update: not possible, the installed version is newer"
LangString failedToKillApp ${LANG_ENGLISH} "{{product_name}} could not be closed. Right-click its icon beside the clock, choose Quit, then try again."
LangString installingWebview2 ${LANG_ENGLISH} "Installing Microsoft WebView2, which the app needs..."
LangString newerVersionInstalled ${LANG_ENGLISH} "The installed version is newer than this one (${VERSION}). To go back, it has to be removed first. To keep it, press Cancel."
LangString older ${LANG_ENGLISH} "older"
LangString olderOrUnknownVersionInstalled ${LANG_ENGLISH} "The installed version is $R4. This setup brings version ${VERSION}. Updating is the simplest way: everything stays as you set it."
LangString silentDowngrades ${LANG_ENGLISH} "A newer version is installed. Without its window, this setup does not replace it with an older one. Start the setup normally instead.$\n"
LangString unableToUninstall ${LANG_ENGLISH} "The installed version could not be removed. Close ${PRODUCTNAME} if it is running and try again, or remove it in Windows Settings under Apps."
LangString uninstallApp ${LANG_ENGLISH} "Remove ${PRODUCTNAME}"
LangString uninstallBeforeInstalling ${LANG_ENGLISH} "Remove the installed version first, then install this one"
LangString unknown ${LANG_ENGLISH} "unknown"
LangString webview2AbortError ${LANG_ENGLISH} "Microsoft WebView2 could not be installed, and the app cannot run without it. Check your internet connection, then start this setup again."
LangString webview2DownloadError ${LANG_ENGLISH} "WebView2 could not be downloaded: $0"
LangString webview2DownloadSuccess ${LANG_ENGLISH} "WebView2 is downloaded"
LangString webview2Downloading ${LANG_ENGLISH} "Downloading Microsoft WebView2, which the app needs..."
LangString webview2InstallError ${LANG_ENGLISH} "WebView2 could not be installed. Error code: $1"
LangString webview2InstallSuccess ${LANG_ENGLISH} "WebView2 is installed"
LangString deleteAppData ${LANG_ENGLISH} "Delete settings and logs too. Saved keys stay in Credential Manager."

; Not texts, but they use what the installer declares before this file, and
; installer.nsh is read too early for that.
Var SameVersionWasThere

; Before the page about the installed version: an older one is there, so choose
; "Update". The installer would choose "Remove first".
Function PreferUpdate
  ReadRegStr $0 SHCTX "${UNINSTKEY}" "DisplayVersion"
  StrCmp $0 "" done
  nsis_tauri_utils::SemverCompare "${VERSION}" $0
  Pop $0
  StrCmp $0 1 0 +2
    StrCpy $ReinstallPageCheck 2
  StrCmp $0 0 0 done
    StrCpy $SameVersionWasThere 1
  done:
FunctionEnd

; The folder page comes next. If "Remove" was chosen for the same version, there
; is nothing left to do; the installer would go on and install it again.
Function .onVerifyInstDir
  StrCmp $SameVersionWasThere 1 0 done
  ReadRegStr $0 SHCTX "${UNINSTKEY}" "DisplayVersion"
  StrCmp $0 "" 0 done
    Quit
  done:
FunctionEnd
