# Changelog

All notable changes to this project are documented here.
Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · Versioning: [SemVer](https://semver.org/).

<!-- Newest on top. Past versions are never rewritten. -->

## [Unreleased]

## [1.1.0] - 2027-01-02

**In short:** a new look, one `Esc` that closes everything, translations that stand exactly on their text, and a first
view that lets you try it at once.

### Added

- **Keep the panel open.** *Keep open* in the panel leaves it there after `Esc`; the next translation goes into it.
- **The same area again.** Press the shortcut, then `Enter`: handy for subtitles and dialogues.
- **The buttons that help.** A message now has the one button for it: *Try again*, *Open Settings*, *Change shortcut*.
- **The installer helps when the app is already there**: repair or remove the same version, update an older one. It
  speaks Turkish on a Turkish Windows.
- A first view that shows how it works, and lets you try it at once. Later it is *How to use* under About.
- **A LibreTranslate server or AI model in your own network works without HTTPS**, by its number address, for example
  `http://192.168.1.10:5000`.

### Changed

- New look for Settings, panel and overlay, with a title bar that follows your theme, and icons drawn for each size.
- **`Esc` closes the panel too**, unless you keep it open. A right click does the same as `Esc`.
- **Starting the app by hand opens Settings**, so you see that it runs. Started by Windows, it stays silent.
- A language chosen in the panel stays your language for the next translation.
- The tray menu is shorter and shows your shortcut. Version and log folder are in Settings, under About.
- A new shortcut needs Ctrl, Alt or Win. A saved one with Shift and a function key keeps working.
- **The translation on the screen is as large as the original**, where there is room. It used to be about a fifth
  smaller.
- **Your own server** (LibreTranslate, AI model): an address that can't be used is named, with what to type instead, and
  nothing is sent until then. Look at it in Settings once after this update.
- **A key belongs to the server it was entered for.** Saved keys keep working. After a change of address the key is
  asked for again.

### Fixed

- **Tables, menus and buttons: every translation stands on its own text.** Texts beside each other or on different
  colours were joined or pushed each other down, and the original showed beside them.
- **Words are no longer cut off.** A longer translation uses the empty room beside it before its letters get smaller.
- The entries of a menu get one letter size.
- **If the screen cannot be captured, the app says so** instead of doing nothing.
- **Removing the app can really delete settings and logs.** The box for it was there before and left them behind.
- The installer carries the app's own icon, and a shortcut on the desktop shows the new icon after an update.
- An open panel no longer gets into the next picture of the screen.
- On a second screen with larger scaling the panel has its right size and no longer runs off the edge.
- Changes made in two windows no longer undo each other.
- Keys of a browser, such as `F5` and `Ctrl+P`, do nothing in the app's windows any more.
- **`Esc` during a translation ends it**: what has not been sent yet stays on your computer, and no panel opens
  afterwards.

### Security

- If the settings cannot be read, or name a service the app does not know, nothing is sent and the app says so.
- Settings says so when a server in your own network is used without encryption.
- Newer versions of libraries with known holes, among them the one that reads the answers of the services.
- Stricter rules for what may reach the log, for requests to your own computer behind a proxy, for what the app's
  windows may do, and for the signature of updates.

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
