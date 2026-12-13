# Changelog

All notable changes to this project are documented here.
Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · Versioning: [SemVer](https://semver.org/).

<!-- acta:track adds entries under [Unreleased], and promotes them to a version on release.
     APPEND-LOG: never rewrite past versions. Newest on top. -->

## [Unreleased]

## [1.0.2] - 2026-12-13

### Added

- **Update from Settings.** Settings → About → *Check for updates* asks GitHub whether a newer version exists;
  *Update now* downloads it, checks its signature, installs it and restarts the app. Nothing is checked unless you
  press the button. Versions before this one have no button — install this one by hand once.

### Changed

- **Translation boxes have a clear edge** — light on a dark background, dark on a light one — so they stand out from
  the screen they cover.
- **A− / A+ on the panel enlarge only the text** — the translation and the original — not the panel's header,
  labels and buttons.
- **The selection frame is 2 px and follows the background**: white over a dark area, deep blue over a light one,
  with a thin contrasting line outside it.

## [1.0.1] - 2026-12-12

### Added

- **Text size.** One setting (100–200%) enlarges both the translation drawn over the screen and the result panel.
  Change it in Settings → Appearance, with A− / A+ on the panel, or with + / − while the translation is on screen.
- **Theme switch** in Settings — System, Light or Dark side by side — applies to Settings and the panel at once.

### Changed

- **Settings redesigned**: grouped cards, every label on the left and every control on the right at one width, buttons
  one size, a short hint under each setting.
- **The result panel sizes itself to the text** — taller for a long translation, wider at a large text size — instead
  of a fixed small box.
- **The screen is no longer dimmed when the overlay opens.** The frozen frame is shown as it was, with a thin
  frame at the edge; only the area outside a selection is lightly dimmed.

### Fixed

- **On a screen scaled above 100%, the overlay could show only the top-left part of the screen, and the app looked
  blurry and pale.** The app now declares per-monitor DPI awareness in its manifest, so Windows never scales it, and
  the overlay sizes the frozen frame by the webview's actual pixel ratio. The startup log line records the DPI mode.

## [1.0.0] - 2026-12-11

The first stable release: everything 0.x promised, verified on two monitors at mixed DPI — including a monitor
left of and above the main one — and now in Turkish as well as English.

### Added

- **Turkish interface.** Settings, the result panel, the overlay, the tray menu and every error message are in
  English and Turkish. "Interface language" in Settings follows Windows by default; changing it applies at once.
- **Minimizing Settings sends it to the tray** instead of the taskbar. Open it again from the tray icon.

### Fixed

- A settings file that couldn't be read, or a shortcut already taken by another app, is now said in Settings —
  it used to reach only the log. An unreadable settings file also opens Settings at startup.

## [0.2.1] - 2026-12-11

### Fixed

- If Windows hands back an all-black image of the screen, the app grabs it once more and, if it is still black, says
  so — with the fullscreen-game advice — instead of reporting "No text found".

## [0.2.0] - 2026-12-11

### Changed

- **The default shortcut is now `Alt+Shift+T`.** `Ctrl+Shift+T` is every browser's "reopen closed tab", and the app
  took it over while running. Installs that already saved `Ctrl+Shift+T` keep it; change it in Settings → Shortcut.

## [0.1.0] - 2026-12-11

The first release. Press a key, drag a box around any text on screen, and read it in your language — drawn over the
original, where the words were.

### Added

- **Capture.** A global hotkey (default `Ctrl+Shift+T`, rebindable) or a tray click freezes every monitor at once;
  drag a box around text, drag again for more, `Esc` to finish.
- **Local OCR** with the recognizer built into Windows. The screen image never leaves the computer.
- **Language from the text.** The source language is detected offline from what was read, and the region is re-read
  with the matching recognizer when one is installed.
- **In-place translation.** Each paragraph is drawn over the original in the original's background colour; menus and
  lists are translated item by item.
- **Result panel** beside the selection: the translation and the original, Copy buttons, and re-translation into any
  language without reading the screen again. Show the result on the text, in the panel, or both.
- **Five translation services:** MyMemory (free, no key — the default), DeepL, Google Cloud Translation, your own
  LibreTranslate server, and any OpenAI-compatible endpoint including local models. Keys are kept in Windows
  Credential Manager. "Test connection" checks a service with one sample sentence.
- **Settings:** target and source language, shortcut, display mode, service, start with Windows, light/dark/system
  theme, and an About section with version and Quit. The first launch opens Settings once, with your Windows
  language preselected.
- **Tray menu:** translate, settings, open the log folder, quit. Running the app again opens Settings.
- **Errors that name the fix** — a missing OCR language, no connection, a used-up daily allowance — and the
  recognized text always stays on screen and copyable when translation fails.

### Privacy

- Only the recognized text is sent, only to the service you chose, only when you make a selection.
- No telemetry, analytics, crash reporting or update checks. Logs hold timings and sizes, never captured text.

### Known limitations

- The installer is not code-signed; Windows SmartScreen asks for confirmation on first run.
- MyMemory's free tier allows about 5,000 characters a day (50,000 with an email in Settings).
- `Ctrl+Shift+T` is also the browsers' "reopen closed tab"; rebind it in Settings if you use that.
- The interface is in English. Language names are shown in their own language.
- OCR quality is that of Windows' engine: very small text can be misread, and a zero can come back as the letter O.
- Verified on two monitors at 100% scaling; a monitor at 150% has not been tested yet.
