---
title: Progress
discipline: project
status: active
updated: 2026-12-29
---

# Progress

> **Purpose.** The current state of the project at a glance. Updated by `/acta:track` after each chunk of work.
> **Related.** [project/roadmap.md](project/roadmap.md) · [../CHANGELOG.md](../CHANGELOG.md) · [project/tech-debt.md](project/tech-debt.md)

## Current Status

**Stage:** usable. Install → hotkey → drag → read the translation over the original text, with no account and no
key. Builds a 3.1 MB NSIS installer and a 4.3 MB MSI.
**Version:** 1.0.2 (2026-12-13) — update from Settings, clearer edges on dark screens. Before it: 1.0.1 (whole-screen overlay at any scale, text size, Settings redesign) and 1.0.0 (Turkish interface, minimize to tray). All built by CI from their tags.
**Active milestone:** none — M1–M7 are done and 1.0.2 is out. M8 (trust and accuracy) has not started.

360 tests pass: 120 TypeScript, 233 Rust unit (16 of them generate the TS types), 7 against the real OCR engine. 4 live tests against MyMemory are
`#[ignore]`d and pass when run. `tsc`, ESLint, Prettier, `cargo fmt` and `cargo clippy -D warnings` are clean.

## Verified on the real app (2026-12-08)

Driven by `scripts/e2e-smoke.ps1` on a two-monitor desktop (both 100%), Turkish Windows, OCR languages en-US + tr.

| Check                                                    | Result                                                        |
| -------------------------------------------------------- | ------------------------------------------------------------- |
| Overlay renders the frozen frame 1:1; drag; `Esc`        | Pass                                                          |
| Crop on the primary and on the secondary monitor         | Pass — logged crop rect equals the drag rect on both           |
| English dialog on Turkish Windows → Turkish              | Pass — detected `en`, re-read with the English recognizer      |
| Translation over the original, light and dark windows    | Pass — opaque box in the sampled background colour             |
| Panel: Copy (checked with `Get-Clipboard`), re-translate to German, close | Pass                                         |
| Second capture while the panel is open                   | Pass, after a fix — the panel used to stay under the overlay   |
| Network cut (dead proxy)                                 | Pass — "Couldn't reach MyMemory", source text stays copyable  |
| Settings: Test connection, Start with Windows on/off     | Pass — real request; `Run` value written and removed           |
| Second launch                                            | Pass — one process, Settings opens                             |
| Release build, same E2E run                              | Pass                                                          |
| NSIS installer: silent install, run, silent uninstall   | Pass — per-user, no admin; Start menu link and uninstall entry created and removed |
| Ten varied captures (2026-12-11): error, game UI, menu, long, 12 px; en/de/es/fr/tr sources; tr/en/de targets | Pass — all aligned and correct; menus now item by item |
| PDFs in Edge: a dense serif paper abstract (en→tr), a slide title (tr→en) | Pass — one OCR slip ("best" → "bc") left the translation intact |
| CI-built installer and portable exe: checksums, silent install, the ten captures again | Pass |
| v0.2.0 from CI: checksums, silent install with no settings file → `Alt+Shift+T` registered and saved, capture translated; 3 more install-and-capture rounds | Pass — one earlier round got an all-black grab (first capture after hours idle); not reproduced, now retried and reported |
| Display scale changed while the app runs (100 → 150 → 100%) | Pass — each capture reads the new scale; crops exact |
| Outbound connections over idle time and two captures | Pass — one endpoint, MyMemory's API host; nothing while idle |
| Real screen content: a Turkish stream chat (tr→en), English game UI headers and hints (en→tr) | Pass — chat translated message by message; icons sometimes read as letters ("S", "n. m m") |
| Mixed DPI (2026-12-11, released exe): 100% + 150%, 125% primary + 100%, and a selection across the 100/150 boundary | Pass — crop rect equals the drag in physical px on every monitor; translation drawn exactly over the source, one box spanning both monitors |
| Monitor moved left of the primary (x = −1920) and above it (y = −1080), app running | Pass — crops at x = −1685 and y = −805 equal the drag; translation drawn in place |
| Turkish interface (2026-12-11): Settings, panel, overlay hints, errors; switched to English live | Pass — Settings and its title switch at once; tray menu rebuilt |
| Minimize Settings | Pass — window destroyed, process stays in the tray at 6–7 MB |
| 20 captures in a row | Pass — working set flat at 39–40 MB with the panel open, 5.8 MB once it closes; 78 ms CPU over the next idle minute; no errors |
| Logs after those captures | Pass — no captured or translated text |
| A DeepL key in Credential Manager, used by Test connection | Pass — "DeepL API anahtarını kabul etmedi"; the key appears in no file under `%APPDATA%\on-screen-translator` |
| Corrupt settings file / shortcut taken by another app | Pass, after a fix — both now shown in Settings; a corrupt file opens Settings at startup |
| Autostart: the `Run` command launched as Windows would; an entry from an old path | Pass — tray only, 17 MB; the stale path is re-pointed at start |
| Uninstall with autostart on | Pass — the NSIS uninstaller removes the `Run` value (pinned by a test on the value name) |

**Confirmed by the maintainer (2026-12-29)**, by hand, no measurements recorded: a reboot with autostart on; install
on a clean machine; DeepL, Google and LLM providers with real keys; the MSI installer; the scaled-screen fix on the
PC that showed the bug.

**Not verified:** 175%+ scaling; RDP; a lock/unlock with the overlay open; exclusive-fullscreen games.

## Measured

Release build unless noted, 1920×1080 primary.

| Metric                                | Measured          | Budget         | Verdict                         |
| ------------------------------------- | ----------------- | -------------- | ------------------------------- |
| Idle working set (before any capture) | 17.9 MB           | ≤ 30 MB        | **Pass**                        |
| Idle private memory                   | 6.3 MB            | —              | —                               |
| Idle CPU over 10 s                    | 0 ms              | ~0%            | **Pass**                        |
| Working set with the panel open       | 39.7 MB           | —              | Trimmed when the last window closes |
| OCR (900×300 crop)                    | 37–40 ms          | part of 200 ms | **Pass**                        |
| MyMemory round trip                   | 0.84–0.85 s       | network        | —                               |
| Installer (NSIS / MSI)                | 3.1 MB / 4.3 MB   | —              | —                               |

The grab on a 3840×1080 desktop takes 47–74 ms in a release build ([TD-12](project/tech-debt.md)).

## In Progress

Nothing in active development. Still open from the [QA sign-off](quality/qa-checklist.md#sign-off): the
hotkey→overlay latency has not been measured.

## Done (recent)

| Date       | What                                                                                            |
| ---------- | ------------------------------------------------------------------------------------------------- |
| 2026-12-29 | Clean machine, reboot, real provider keys and the MSI confirmed by the maintainer |
| 2026-12-13 | **1.0.2** — update from Settings, signed ([ADR-0010](architecture/adr/0010-update-on-request.md)); clearer edges on dark screens |
| 2026-12-12 | **1.0.1** — DPI awareness in the manifest, text size, panel sized to its text, Settings redesign |
| 2026-12-08 | **M3 — translation.** Five providers, MyMemory keyless default, Credential Manager ([ADR-0006](architecture/adr/0006-mymemory-keyless-default-and-block-batching.md)) |
| 2026-12-08 | Source language from the text, re-read with the matching recognizer ([ADR-0007](architecture/adr/0007-source-language-from-the-text.md)) |
| 2026-12-08 | **M4 — the result.** In-place boxes in the sampled background colour; panel with copy and re-translate |
| 2026-12-08 | **M5 — settings.** How-to card, shortcut recording, providers, Test connection, autostart, theme, first run |
| 2026-12-08 | Fixed: adaptive threshold destroyed sparse light-on-dark text (TD-11); panel hidden under the next overlay; duplicate tray icon |
| 2026-12-08 | First end-to-end runs on real hardware, debug and release |
| 2026-11-16 | **M2 — OCR.** Pre-processing ladder, `OcrEngine` trait, `Windows.Media.Ocr`, line assembly       |
| 2026-11-16 | Six fixture tests against the real engine, with boxes asserted against measured ink ([ADR-0005](architecture/adr/0005-ocr-test-fixtures-are-rendered.md)) |
| 2026-11-16 | `recognize_region` added to the IPC contract; `confidence` is nullable across it (TD-09)        |
| 2026-11-16 | FR-31/FR-32/FR-33 corrected to what the engine actually does (TD-09, TD-10, TD-11)              |
| 2026-09-22 | Rust core: tray, single instance, hotkey, capture, crop, `otr://` protocol, settings, logging   |
| 2026-09-22 | `geometry.rs` — the Rust twin of `coords.ts`, incl. crops from a negative-origin desktop         |
| 2026-09-22 | Fixed: Quit did nothing. `prevent_exit()` was unconditional and blocked the user's own Quit      |
| 2026-09-22 | Redesigned the app icon — the first one spelled a Turkish word and baked in one language pair    |
| 2026-09-22 | Frontend scaffold: Vite 7 + React 19 + TS strict + Tailwind v4, three window entries             |
| 2026-09-22 | `coords.ts` (49 tests) and `fitText.ts` (17 tests); ESLint enforces the IPC boundary             |

## Blocked

Nothing is blocked. Open decision: [PRD Q2](product/prd.md#open-questions) (code signing vs. SmartScreen).

## Next Up

1. **M8 — trust and accuracy**, if and when real use shows what it should fix. Nothing is owed for 1.0.

See [project/roadmap.md](project/roadmap.md) for the full milestone sequence.
