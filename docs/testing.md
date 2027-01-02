---
summary: What is tested by machine and what by hand, the full list of hand checks, what was verified on which screens, and what never was.
updated: 2027-01-02
---

# Testing

**Test what breaks silently.** If the overlay does not open, everybody sees it. If a box lies 20 pixels off on a second monitor, the reader blames the translation. So the suite is narrow and deep: mathematics, packing, settings, failures. There is no coverage goal, because it would reward tests of simple components.

## Done means

- You saw it work in the real program, not only in the tests.
- **Anything that touches capture, coordinates or windows ran on two monitors with different scaling.** CI has one virtual screen at 100 %, so its green light proves nothing here. Two monitors are enough: `scripts/display-scale.ps1` changes the scaling of one of them and back.
- A repaired fault has a test that fails without the repair.
- Nothing new runs while idle.
- The documents are right again.

## By machine

Recorded for version 1.0.2: 360 tests. 120 in TypeScript, 233 unit tests in Rust (16 of them write the TypeScript types), 7 against the real Windows engine. Commands: [architecture.md](architecture.md#commands).

- **Pure parts** (`geometry`, `coords`, `assemble`, `batch`, `fitText`, settings): with negative origins, many scale factors, broken files.
- **Services** against recorded answers, without network or keys. There are no service keys in CI. Four tests against the real MyMemory are `#[ignore]`d; run them before a release with `cargo test --test translate_live -- --ignored`.
- **The log** (`tests/log_privacy.rs`): with `RUST_LOG=trace`, a request with an invented text, email and key and a panic that holds the text leave none of them in the file.
- **Reading** (`tests/ocr_fixtures.rs`) draws its own text, always at a negative origin, and compares the positions with the real ink ([decision 0005](decisions/0005-ocr-test-fixtures-are-rendered.md)). Expectations are lower limits, because fonts and language packs differ. **Without a recognizer these tests skip themselves**, so a green run there says nothing about reading. Missing: blurred or resampled text and game fonts (TD-11).
- **The whole program**: `scripts/e2e-smoke.ps1` presses the shortcut, drags a box and saves pictures, which a person reads. It takes over mouse and keyboard.

Not tested on purpose: how components look (three small windows), and Windows' own engine.

## By hand

Before a release, in full, on three kinds of computer: one monitor; **two with different scaling**; a clean Windows without developer tools, with another language.

**Install and start**
- [ ] The NSIS installer needs no administrator; the portable file runs from any folder; it also works where WebView2 was missing
- [ ] First start: tray icon, Settings opens with the first view, no console. Later starts by hand open Settings at General, a start by Windows opens nothing
- [ ] The target language is that of Windows, and a first translation works without any setting
- [ ] Settings of the previous version are still there
- [ ] Uninstalling removes program, icon and autostart entry

**Tray and shortcut**
- [ ] Left click, every menu entry, tooltip; a second start opens Settings and makes no second icon
- [ ] Quit ends the process, also in the middle of a capture; the icon returns after Explorer restarts
- [ ] Shortcut from Explorer, a browser, a fullscreen video, a game; holding it or pressing it again does nothing more
- [ ] A new shortcut works at once and after a restart; a taken one is reported and the old one stays

**Overlay and panel**
- [ ] A running video stands still; every monitor is covered exactly; no dimming before the first drag
- [ ] At 125 % or more the whole screen is shown and text is sharp
- [ ] A box on the second monitor, across the border, and on a monitor left of or above the primary reads exactly what lies inside
- [ ] `Esc` and a right click close in every state, the panel too unless it is kept open, and the earlier window has the focus again; a single click does nothing; a second box works without the shortcut
- [ ] Translations lie over their originals on light and dark ground, readable, not over each other; cut ones show in full on hover
- [ ] A table with coloured rows, a menu with shortcuts, three buttons in a row: each translation in its own cell, no original beside it, no word cut without "…"
- [ ] The panel stays on the monitor near all four edges, copies exactly, translates again, closes with `Esc`
- [ ] All three display modes; text size 150 % in both places; monitor unplugged or scaling changed between two captures

**Reading and translating**
- [ ] Paragraph, small text (11–13 px), pale text, light on dark, monospace, a menu; an empty area says so and stays open
- [ ] A missing language pack is named with its link
- [ ] Each service with a right and a wrong key; network cut during a capture: clear message, source text stays; a whole page

**Settings**
- [ ] Every field works at once and after a restart; changing the service and back keeps the key
- [ ] A broken settings file leads to defaults and a notice; broken or locked while running, the chosen service stays
- [ ] Update: newest version, offline, and from the previous version to the new one with settings kept

**Privacy and load**
- [ ] One capture makes one request to the chosen service, without a picture; nothing at start, while idle or on quit
- [ ] A fresh log and the settings file hold neither a test key nor a sentence from a test capture
- [ ] Idle memory under 30 MB and no processor time; 20 captures in a row leave no more memory in use

## What was verified

**Measured or watched on the real program, 8 to 11 December 2026**, two 1920×1080 monitors, Turkish Windows 11, English and Turkish recognizers, up to version 1.0.0:

- Scaling 100 + 150 %, 125 + 100 %, a box across the 100/150 border, a monitor left of (x = −1920) and above (y = −1080) the primary, scaling changed while running: the selection read was exactly the one drawn.
- Ten different captures (error, game menu, list, long text, 12 px; five source languages, three target languages), PDF in a browser, a stream chat, game texts.
- Network cut, wrong DeepL key, corrupt settings, taken shortcut, second start, autostart entry with an old path.
- NSIS installer: silent installation and removal, with the autostart entry.
- Connections while idle and during two captures: only MyMemory, and nothing while idle. Logs without captured text.
- 20 captures in a row without growing memory.

**12 December 2026:** the cut-off, blurred overlay was reproduced at 125 % and repaired in 1.0.1.

**Confirmed by the maintainer by hand on 29 December 2026 for 1.0.2, without details or measurements:** a restart with autostart, a clean computer, DeepL, Google and an OpenAI-compatible service with real keys, the MSI, and the repaired overlay on the computer that had shown the fault.

**2 January 2027, 1.1.0, real keys, mouse and MyMemory**, the same two monitors:

- 100 + 150 %, 150 + 100 % and a box across the border: selection, reading and drawing stand where they belong. The panel was sized twice on a monitor of another scale and ran off the edge; repaired and tried again at both arrangements.
- Two pages with tables on blue, white and red ground, tight rows, cells of two lines, coloured bars and a paragraph, at 100 %, and one of them with the second monitor at 150 %: every translation in its own cell, on its own colour, no original beside it. One short word in a heading was not read in a large selection, and was read in a smaller one.
- The installer by its window, in Turkish: repair brings back a deleted file, remove with the box ticked leaves nothing, update from 1.0.2 keeps the settings; also without questions, as the update button does it.
- `Esc` closes everything, `Enter` reads the same area again.
- Shortcut to first picture with no other window of the app open (TD-04): 1.0.2 465–487 ms in 6 tries, 1.1.0 476–526 ms in 12. With Settings open, 1.0.2 took 243–289 ms in 6 tries.
- 1.1.0 installed over the running 1.0.2 by its installer: one entry, settings kept, shortcut registered; nothing left after removing but the settings folder.
- The published 1.1.0: installed from the files GitHub built, one translation with MyMemory. The update button in 1.0.2 found it, installed it and started it again within 4 seconds, with the settings kept.
- Not tried: Windows 10, a screen reader, a monitor left of or above the primary.

## What never was

- Scaling of 175 % and more
- Remote desktop sessions
- Locking and unlocking with the overlay open
- Games in exclusive fullscreen
- Restart of Explorer; unplugging a monitor while the program runs
- The time from shortcut to overlay (NFR-P1), and memory and capture time with 4K monitors
