# on-screen-translator

**Press a key, drag a box, read it in your language — without leaving what you're doing.**

A free, open-source Windows tool that lives in your system tray. Trigger it with a hotkey, select any region of your
screen exactly like Lightshot, and the text inside is recognized and translated — then drawn **back over the
original text**, where the words actually were, without leaving the capture overlay.

Built for anyone who reads a language they don't speak on screen: game UIs, installers, error dialogs, scanned PDFs,
subtitles, screenshots, remote desktop sessions — all the text you can't select and can't paste into a translator.

## Install

1. Download **`on-screen-translator_x.y.z_x64-setup.exe`** from the
   [Releases page](https://github.com/erenisci/on-screen-translator/releases) (about 2 MB).
2. Run it. Windows will probably show **"Windows protected your PC"** — the app is not code-signed yet, because a
   certificate costs money every year and this project has no revenue
   ([TD-03](docs/project/tech-debt.md)). Click **More info → Run anyway**. The installer needs no admin rights.
3. The Settings window opens once, with your Windows language already chosen as the target. Close it — the app
   keeps running in the tray (click **^** next to the clock if you don't see the icon).

That's it. No account, no key.

## Use

1. Press **`Ctrl+Shift+T`** anywhere (or click the tray icon). The screen freezes.
2. Drag a box around the text you want to read.
3. The translation appears **on top of the original text**, plus a small panel beside it with **Copy** buttons and a
   **Translate to** menu. Drag another box to translate something else; press **`Esc`** to finish.

**If something doesn't work**

| You see                                       | Do this                                                                                     |
| --------------------------------------------- | -------------------------------------------------------------------------------------------- |
| "Windows can't read …" / missing language     | Settings → **Add a language** → install the language with its optical character recognition feature |
| "Today's free translation allowance is used up" | Settings → Translation → type your email (raises the free limit tenfold) or pick another service |
| "Couldn't reach MyMemory"                     | Check the internet connection; the recognized text is still in the panel to copy            |
| Ctrl+Shift+T reopens a browser tab instead    | Settings → Shortcut → click the box and press another combination                           |
| Nothing seems to happen when you run it again | It's already running — running it again opens Settings                                      |

Logs (timings and sizes only, never your text) are under **tray menu → Open log folder**.

## Features

- **One-keypress capture** — a global hotkey freezes the screen; drag to select, just like Lightshot
- **Read it where it was** — the translation is drawn over the original text blocks, not dumped into a text box
- **Keep going** — select another region without pressing the hotkey again
- **Your language** — the target language defaults to your Windows display language; nothing is hardcoded to English
- **Copyable** — an always-on-top panel with the source text and the translation, each with a copy button
- **Tray-only** — no taskbar entry, no window to manage. Optionally starts with Windows
- **Fast and light** — about a second for a paragraph, ~18 MB of RAM while idle, nothing running until you press the key
- **Free by default** — translates through [MyMemory](https://mymemory.translated.net/) with no key; switch to DeepL,
  Google, your own LibreTranslate server, or any OpenAI-compatible endpoint (including a local model) in Settings
- **Multi-monitor** — the coordinate model is built for mixed DPI; verified on two monitors at 100%, a 150% screen
  is not yet tested

## Privacy

This app registers a global hotkey and captures your screen, so it should tell you exactly what it does with that.
These are design commitments, enforced in the architecture rather than promised in a policy:

- **Your screen never leaves your machine.** OCR runs locally using the OCR engine built into Windows. No image is
  ever uploaded.
- **Only the extracted text is sent**, only to the translation provider *you* chose, only when you ask for a
  translation.
- **No telemetry.** No analytics, no crash reporting, no update pings. The app makes no outbound request you didn't
  initiate.
- **Nothing captured is written to disk** — not images, not text, not in the logs.
- **Your API keys** are stored in Windows Credential Manager, never in a config file and never in a log.

All network access is confined to one module so you can verify this yourself rather than take our word for it.
Details: [docs/operations/security.md](docs/operations/security.md).

## How it works

```
hotkey → capture the whole virtual desktop once (the screen freezes)
       → you drag a selection
       → crop from that frame (no re-capture)
       → pre-process → OCR locally (Windows.Media.Ocr)
       → detect the language from the text (offline) → one batched translation request
       → draw the result over the original text
```

**Tauri v2** with a **Rust core** and a **React + TypeScript + Tailwind** frontend. The Rust side owns the hotkey,
capture, OCR, translation, and secrets; the frontend only draws. Electron was ruled out because a resident Chromium
costs roughly 8× the idle memory budget for an app that sits idle 99% of the time.

Translation providers are pluggable — **MyMemory** (keyless default), **DeepL**, **Google Translate**,
**LibreTranslate** (your own server), or any **OpenAI-compatible LLM endpoint**. Keys are your own, stored in
Windows Credential Manager. No key ships with the app and there is no backend.

Architecture: [docs/architecture/overview.md](docs/architecture/overview.md) · The four load-bearing decisions and
their trade-offs: [docs/architecture/adr/](docs/architecture/adr/README.md)

## Building from source

### Requirements

| Tool                     | Notes                                                             |
| ------------------------ | ------------------------------------------------------------------- |
| Windows 10 (1809+) or 11 | `Windows.Media.Ocr` needs 1809 or newer                            |
| Node.js 20+              | Frontend build                                                     |
| Rust (stable, MSVC)      | `winget install Rustlang.Rustup`                                   |
| VS Build Tools 2022      | "Desktop development with C++" workload — provides the MSVC linker |
| WebView2 runtime         | Already present on Windows 11 and most Windows 10 installs         |

```powershell
winget install Rustlang.Rustup
rustup default stable-x86_64-pc-windows-msvc
winget install Microsoft.VisualStudio.2022.BuildTools `
  --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

### Run

```bash
git clone https://github.com/erenisci/on-screen-translator
cd on-screen-translator
npm install
npm run tauri dev      # run from source
npx tauri build        # installers in src-tauri/target/release/bundle/{nsis,msi}
```

Checks:

```bash
npm test && npm run typecheck && npm run lint      # frontend
cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings
cargo test --test translate_live -- --ignored      # hits the real MyMemory service
```

Full setup and the things that will confuse you in the first hour:
[docs/onboarding.md](docs/onboarding.md).

## Project Structure

See [docs/engineering/project-structure.md](docs/engineering/project-structure.md).

## Documentation

This project is documentation-first: the docs are the source of truth and were written before the code.
Full index in [docs/](docs/README.md). Key entry points:

- Product & scope → [docs/product/prd.md](docs/product/prd.md)
- Architecture → [docs/architecture/overview.md](docs/architecture/overview.md)
- Setup & first hour → [docs/onboarding.md](docs/onboarding.md)
- Roadmap → [docs/project/roadmap.md](docs/project/roadmap.md)
- Current status → [docs/progress.md](docs/progress.md)

## Contributing

Issues and pull requests are welcome. Before opening a PR, please read
[docs/onboarding.md](docs/onboarding.md) — especially the "five things that will confuse you" section — and walk
[docs/engineering/self-review-checklist.md](docs/engineering/self-review-checklist.md).

One thing worth knowing up front: **anything touching screen capture, coordinates, or windows must be tested on a
multi-monitor setup with different scaling factors.** That is where this project's worst bugs live, and a
single-monitor test cannot find them.

## License

[MIT](LICENSE)
