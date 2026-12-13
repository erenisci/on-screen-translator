<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" alt="on-screen-translator icon" />

# on-screen-translator

**Press a key, drag a box, read it in your language — right where it was.**

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4)
![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/core-Rust-B7410E?logo=rust&logoColor=white)
![React](https://img.shields.io/badge/UI-React%2019%20%2B%20TypeScript-61DAFB?logo=react&logoColor=black)

<img src="docs/assets/demo.gif" alt="Pressing the hotkey over an English dialog, dragging a box around its text, and the Turkish translation appearing over the original text with a panel beside it" width="900" />

</div>

A free, open-source Windows tray utility. A global hotkey freezes the screen, you drag a box around any text, and the
text is recognized **locally** and translated — then drawn **back over the original**, in the original's colours,
without leaving the overlay. A small panel beside the selection holds the full text, copy buttons, and a
"translate to" menu.

It is built for the text you can't select and can't paste into a translator: game UIs, installers, error dialogs,
scanned PDFs, video subtitles, remote desktop sessions, screenshots.

- [Install](#install) · [Use](#use) · [Features](#features) · [Translation providers](#translation-providers) ·
  [Privacy](#privacy)
- [How it works](#how-it-works) · [Performance](#performance) · [Building from source](#building-from-source) ·
  [Testing](#testing) · [Known limitations](#known-limitations) · [Contributing](#contributing)

## Install

1. Download **`on-screen-translator_x.y.z_x64-setup.exe`** (~2 MB) from
   [Releases](https://github.com/erenisci/on-screen-translator/releases).
2. Run it. Windows SmartScreen will likely say **"Windows protected your PC"**: the binary is not code-signed yet
   ([TD-03](docs/project/tech-debt.md)). Choose **More info → Run anyway**. The installer is per-user and needs no
   admin rights.
3. Settings opens once, with your Windows display language preselected as the target. Close it — the app stays in
   the tray (click **^** next to the clock if the icon is hidden).

No account, no API key.

## Use

| Step | Action                                                                                         |
| ---- | ---------------------------------------------------------------------------------------------- |
| 1    | Press **`Alt+Shift+T`** anywhere, or left-click the tray icon. The screen freezes.             |
| 2    | Drag a box around the text.                                                                    |
| 3    | Read the translation in place. Drag again to translate something else; **`Esc`** to finish.    |

The tray menu has **Translate text on screen**, **Settings…**, **Open log folder** and **Quit**. Launching the app
again while it is running opens Settings.

<details>
<summary><b>Troubleshooting</b></summary>

| You see                                          | Do this                                                                                              |
| ------------------------------------------------ | ---------------------------------------------------------------------------------------------------- |
| "Windows can't read …" / a missing language      | Settings → **Add a language** → install the language with its *optical character recognition* feature |
| "Today's free translation allowance is used up"  | Settings → Translation → add an email (raises MyMemory's daily limit 10×) or pick another service     |
| "Couldn't reach MyMemory"                        | Check the connection. The recognized text stays in the panel, ready to copy                          |
| The shortcut does nothing, or another app reacts | Settings → Shortcut → click the field and press another combination                                  |

Logs live under **tray → Open log folder**. They contain timings, sizes and error codes — never captured text.

</details>

## Features

<table>
<tr>
<td width="62%" valign="top">

<img src="docs/assets/result.png" alt="An English dialog with its heading and body replaced in place by the Turkish translation, and a dark result panel beside it showing the translation and the original with Copy buttons" />

</td>
<td valign="top">

<img src="docs/assets/settings.png" alt="The Settings window: how-to card, language, capture, translation service, general and about sections" width="300" />

</td>
</tr>
</table>

- **In-place translation.** Each paragraph is translated as a whole and drawn over the union of its lines, on an
  opaque box in the background colour sampled from the frozen frame, sized from the measured line height.
- **Capture once, select many times.** The whole virtual desktop is grabbed on the hotkey; every selection is a crop
  of that frame, so a second selection costs no second capture.
- **Language from the text, not the OS.** The source language is detected offline from the recognized text, and the
  region is re-read with the matching OCR recognizer when one is installed — so an English dialog on a Turkish
  Windows is read as English.
- **The source survives failure.** If translation fails (offline, quota, bad key), the recognized text stays on
  screen and copyable, with an error that names the fix.
- **Panel with re-translate.** Copy the original or the translation; translate into any other language without
  re-reading the screen. Display mode: on the text, in the panel, or both.
- **Tray-only and idle-cheap.** No taskbar entry, no timers, no background work. Optional start with Windows.
- **Multi-monitor.** One physical-pixel coordinate space across the virtual desktop, negative origins included.
  Verified on mixed DPI (100% + 150%, 125% + 100%) and across the boundary between monitors.
- **English and Turkish interface.** Follows the Windows display language by default; switch in Settings.

## Translation providers

| Provider                      | Key         | Notes                                                                                       |
| ----------------------------- | ----------- | ------------------------------------------------------------------------------------------- |
| **MyMemory** (default)        | none        | ~5,000 chars/day per IP; 50,000 with an optional contact email. 500 chars per request       |
| **DeepL**                     | required    | Free (`:fx`) and Pro keys; the endpoint is picked from the key                               |
| **Google Cloud Translation**  | required    | v2 API                                                                                      |
| **LibreTranslate**            | optional    | Your own server (`https://`, or `http://localhost`). The public instance requires a key      |
| **OpenAI-compatible endpoint**| optional    | OpenAI, a gateway, or a local Ollama / LM Studio model                                       |

Keys are stored in **Windows Credential Manager**; the webview can set, test and remove a key but never read one.
Every provider sits behind one `TranslationProvider` trait and one `Transport`, so adding one is a single file plus
recorded-response tests ([ADR-0003](docs/architecture/adr/0003-translation-provider-abstraction.md),
[ADR-0006](docs/architecture/adr/0006-mymemory-keyless-default-and-block-batching.md)).

## Privacy

A tool that registers a global hotkey and captures the screen owes a precise account of what it does. These are
enforced in the architecture, not promised in a policy:

- **The image never leaves the device.** OCR is `Windows.Media.Ocr`, on-device. Nothing captured is written to disk
  or logged — not images, not text, at any log level.
- **Only the recognized text is sent**, only to the provider you chose, only when you make a selection.
- **No telemetry, analytics or crash reporting, and no automatic update check.** No outbound request you didn't
  initiate. *Check for updates* in Settings asks GitHub for the latest version only when you press it; an update is
  installed only when you then press *Update now*, and only if its signature checks out.
- **Two egress points, both on request.** Translation code lives in
  [`src-tauri/src/translate/`](src-tauri/src/translate/); the update check in
  [`src-tauri/src/updater.rs`](src-tauri/src/updater.rs). Nothing else opens a socket. The frontend has no network,
  filesystem or OS access at all.

Details: [docs/operations/security.md](docs/operations/security.md).

## How it works

```mermaid
flowchart LR
    H([Hotkey]) --> C["Capture the virtual desktop once<br/>(GDI BitBlt, physical pixels)"]
    C --> O["Overlay shows the frozen frame<br/>drag → selection"]
    O --> K["Crop from the frame<br/>(no re-capture)"]
    K --> P["Pre-process<br/>gray · upscale small text · contrast"]
    P --> R["OCR<br/>Windows.Media.Ocr"]
    R --> L["Detect language from text<br/>re-read with matching recognizer"]
    L --> T["Translate paragraphs<br/>one batched request"]
    T --> D["Draw over the original<br/>+ result panel"]
```

**Tauri v2** with a **Rust** core and a **React + TypeScript + Tailwind** frontend. The core owns the hotkey,
capture, OCR, translation, secrets and every OS call; the three webviews (overlay, panel, settings) only draw, and
talk to the core through one typed IPC module ([`src/lib/ipc.ts`](src/lib/ipc.ts),
[contract](docs/architecture/api.md)). Electron was ruled out: a resident Chromium costs several times the idle
memory budget of an app that is idle almost all the time.

```
src-tauri/src/
├─ capture/       virtual-desktop grab, monitor topology, rect math (pure, heavily tested)
├─ preprocess.rs  conditional pre-processing ladder
├─ ocr/           OcrEngine trait, Windows.Media.Ocr, line → paragraph assembly
├─ translate/     THE network module: providers, batching, language detection, HTTP transport
├─ pipeline.rs    crop → preprocess → OCR → translate → present
├─ secrets.rs     Credential Manager — the only code that touches keys
└─ ipc.rs, tray.rs, windows_mgr.rs, settings.rs, autostart.rs, desktop.rs
src/
├─ lib/coords.ts  the ONLY CSS ↔ physical-pixel conversion
├─ overlay/  panel/  settings/
```

The load-bearing decisions, each with alternatives and trade-offs, are recorded as ADRs:

| ADR                                                                           | Decision                                                    |
| ----------------------------------------------------------------------------- | ----------------------------------------------------------- |
| [0001](docs/architecture/adr/0001-initial-architecture.md)                    | Tauri v2 + Rust core, presentation-only frontend            |
| [0002](docs/architecture/adr/0002-ocr-engine.md)                              | `Windows.Media.Ocr` behind an engine trait                  |
| [0003](docs/architecture/adr/0003-translation-provider-abstraction.md)        | Pluggable providers, batched requests                       |
| [0004](docs/architecture/adr/0004-capture-and-coordinate-model.md)            | Capture once into virtual-desktop physical pixels           |
| [0005](docs/architecture/adr/0005-ocr-test-fixtures-are-rendered.md)          | OCR fixtures are rendered at test time, not committed       |
| [0006](docs/architecture/adr/0006-mymemory-keyless-default-and-block-batching.md) | MyMemory as the keyless default; translate by paragraph |
| [0007](docs/architecture/adr/0007-source-language-from-the-text.md)           | Source language from the text, not the recognizer           |

## Performance

Measured on the release build, 1920×1080 primary display:

| Metric                              | Measured         | Budget   |
| ----------------------------------- | ---------------- | -------- |
| Idle memory (working set)           | 17.9 MB          | ≤ 30 MB  |
| Idle CPU                            | 0 ms over 10 s   | ~0%      |
| OCR, 900×300 region                 | ~40 ms           | ≤ 200 ms |
| Translation round trip (MyMemory)   | ~0.85 s          | network  |
| Installer (NSIS / MSI)              | 2.1 MB / 3.1 MB  | —        |

Windows are created on demand and destroyed after use, and the working set is trimmed once the last one closes, so
memory returns to the idle level after every capture. Details and open items:
[docs/progress.md](docs/progress.md).

## Building from source

| Tool                     | Notes                                                              |
| ------------------------ | ------------------------------------------------------------------ |
| Windows 10 (1809+) or 11 | `Windows.Media.Ocr` needs 1809 or newer                            |
| Node.js 20+              | Frontend build                                                     |
| Rust stable (MSVC)       | `winget install Rustlang.Rustup`                                   |
| VS Build Tools 2022      | "Desktop development with C++" workload — provides the MSVC linker |
| WebView2 runtime         | Present on Windows 11 and most Windows 10 installs                 |

```bash
git clone https://github.com/erenisci/on-screen-translator
cd on-screen-translator
npm install
npm run tauri dev       # run from source
npx tauri build         # installers → src-tauri/target/release/bundle/{nsis,msi}
```

The first hour of setup, and the five things that will confuse you: [docs/onboarding.md](docs/onboarding.md).

## Testing

```bash
npm test && npm run typecheck && npm run lint            # frontend: Vitest, tsc --strict, ESLint
cd src-tauri
cargo test                                               # unit + OCR fixtures against the real engine
cargo clippy --all-targets -- -D warnings
cargo test --test translate_live -- --ignored            # live checks against MyMemory (network)
```

- **300+ tests.** Coordinate math is tested across a grid of scale factors and negative virtual-desktop origins on
  both sides of the IPC boundary; every provider is tested against recorded responses with no network.
- **OCR fixtures are rendered, not committed.** Text is drawn with GDI at test time, so bounding boxes are asserted
  against measured ink rather than hand-entered numbers
  ([ADR-0005](docs/architecture/adr/0005-ocr-test-fixtures-are-rendered.md)).
- **End to end.** [`scripts/e2e-smoke.ps1`](scripts/e2e-smoke.ps1) drives the real app — hotkey, drag, `Esc` — over a
  known test window and saves a screenshot of each stage.

Strategy and what is deliberately not tested: [docs/quality/testing-strategy.md](docs/quality/testing-strategy.md).

## Known limitations

Tracked honestly in [docs/project/tech-debt.md](docs/project/tech-debt.md). The ones you are most likely to meet:

- **Unsigned binary** — expect a SmartScreen prompt on first run (TD-03).
- **The keyless default has a daily limit** and depends on a free third-party service (TD-02).
- **OCR accuracy is bounded by `Windows.Media.Ocr`** and by which recognizer languages are installed (TD-01).
- **Exclusive-fullscreen games** may not be capturable; borderless windowed mode works (TD-07).

Roadmap: [docs/project/roadmap.md](docs/project/roadmap.md).

## Contributing

Issues and pull requests are welcome. The docs are the source of truth — start with
[docs/onboarding.md](docs/onboarding.md), the invariants in [CLAUDE.md](CLAUDE.md), and the
[self-review checklist](docs/engineering/self-review-checklist.md).

Anything touching screen capture, coordinates or windows must be checked on a **multi-monitor, mixed-DPI** setup:
that is where this project's worst bugs live, and a single-monitor test cannot find them.

## License

[MIT](LICENSE)
