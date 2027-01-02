---
summary: What the program is, for whom, every requirement (FR numbers), every budget with its measured value (NFR numbers), and what will never be built.
updated: 2027-01-02
---

# Product

A free, open-source Windows tray program. A shortcut freezes the screen, the person drags a box around text, and the translation is drawn over the original in the same place. It is for text that cannot be selected: games, installers, error dialogs, scanned PDFs, video subtitles, remote sessions.

[frame.md](frame.md) says who it is for and what binds everybody who works on it. This document holds the numbered requirements. Code comments point to these numbers, so a number is never reused or changed.

**Why it exists.** In the comparison made when the project began, browser translators could not read the screen, PowerToys Text Extractor did not translate, Google Lens was made for phones, and the commercial screen translators were closed and paid or carried ads. Nothing free, open and checkable did the whole loop on Windows.

**Who uses it.** First the person who reads a foreign language on screen every day; the author's own case is a Turkish speaker with English programs. Then players (fullscreen, fast), developers (small monospace text), students (paragraphs they can copy), support staff (one screenshot, no setup).

## What it must do

All of these are built, except where a line says otherwise.

| No. | Requirement |
| - | - |
| FR-01 | No taskbar entry, no console window, exactly one tray icon. |
| FR-02 | The tray menu offers capture, Settings and Quit. Quit ends the process completely. |
| FR-03 | Left click on the tray icon captures, right click opens the menu. |
| FR-04 | One instance only. A second start opens Settings in the running one. |
| FR-05 | Can start with Windows. Off by default. |
| FR-06 | Minimising Settings sends it to the tray and leaves no WebView2 process behind. |
| FR-10 | A global shortcut, `Alt+Shift+T` by default, starts a capture from any program. |
| FR-11 | The shortcut can be changed in Settings and stays after a restart. |
| FR-12 | If another program owns the shortcut, this is shown and the previous one stays active. |
| FR-20 | The whole virtual desktop is captured once and shown as a frozen picture. |
| FR-21 | The overlay covers all monitors exactly, also with different scaling per monitor. |
| FR-22 | While a box is drawn, a light scrim lies outside it and the inside stays at full brightness. Before the first drag nothing is dimmed. |
| FR-23 | Dropped in 1.1: the size of the selection is not shown, nobody translating needs it ([site.md](site.md)). |
| FR-24 | `Esc` or a right click cancels and closes the overlay. |
| FR-25 | A selection under 8×8 physical pixels is a mis-click and is ignored. |
| FR-26 | After a result, a new box can be dragged without pressing the shortcut again. |
| FR-30 | The selection is cut out of the frozen picture. The screen is never captured a second time. |
| FR-31 | The cut-out is made larger, grey and richer in contrast before reading, where that helps. It must never read worse than without (TD-11). |
| FR-32 | Each line comes with text and position, and a confidence value if the engine has one. The Windows engine has none (TD-09). |
| FR-33 | The source language is detected offline from the text that was read. Settings can fix it instead. |
| FR-34 | A missing Windows language pack is named, with a link to the Windows setting. |
| FR-35 | No text found: say so and leave the overlay open. |
| FR-40 | The target language starts as the language of the regional format of Windows and can be changed. On purpose not the display language: an English Windows with Turkish formats belongs to somebody who reads Turkish. |
| FR-41 | Five services: MyMemory (default, no key), LibreTranslate, DeepL, Google, any OpenAI-compatible endpoint. |
| FR-42 | One request per capture, never one per line. MyMemory's cap is the only exception (invariant 4). |
| FR-43 | Text already in the target language is shown as it is, without a request when this is known offline. |
| FR-44 | A failed translation names cause and next step, and the text that was read stays visible and can be copied. |
| FR-45 | Only text is sent. The picture never leaves the computer. |
| FR-50 | The translation is drawn over the original, paragraph by paragraph. |
| FR-51 | Long translations shrink, then wrap and grow, then are cut with the full text on hover. |
| FR-52 | The panel shows source and translation, each with a copy button. |
| FR-53 | The panel has no frame, stays on top and closes with `Esc`. |
| FR-54 | The panel translates again into another language without a new capture or a new reading. |
| FR-55 | Result on the text, in the panel, or both. |
| FR-60 | Every setting is saved and works without a restart. |
| FR-61 | Settings are one JSON file. A broken file leads to defaults and a visible notice, never to a crash or a silent reset. |
| FR-62 | Keys live in Windows Credential Manager, never in the settings file or a log. |
| FR-63 | "Test connection" makes one real request with a fixed sentence and names the exact failure. |
| FR-64 | No telemetry and no request the person did not start. |
| FR-65 | The whole interface exists in English and Turkish and follows Windows by default. |
| FR-66 | One text size (100, 125, 150, 175, 200 %) for overlay and panel, changeable from all three windows. |
| FR-67 | Updating from Settings with two button presses, signed, never by itself. |

FR-90 to FR-96 are the ideas that were put off; see [Later and never](#later-and-never).

## Budgets and qualities

Speed is the product: a translator that takes three seconds loses against switching windows. The values were recorded on a release build of version 1.0.x in December 2026 on a desktop with two monitors, 1920×1080 primary.

| No. | Budget | Measured |
| - | - | - |
| NFR-P1 | Shortcut to visible overlay under 250 ms (95 %) | **Missed: 465–526 ms** to the first picture, the same in 1.0.2 and 1.1.0 (TD-04). About 250 ms while another window of the app is open. The capture alone: 47–74 ms for 3840×1080 |
| NFR-P2 | Mouse release to translation under 1 s (half of all), 2 s (95 %). A progress note only after 300 ms | MyMemory answers in 0.84–0.85 s, reading takes 37–40 ms |
| NFR-P3 | Cut, prepare and read under 200 ms for 800×400 | 37–40 ms for reading 900×300 |
| NFR-P4 | Idle memory at most 30 MB | 17.9 MB working set, 6.3 MB private |
| NFR-P5 | Idle processor about 0 % | 0 ms over 10 s |
| NFR-P6 | At most 400 MB while capturing 4K monitors, given back afterwards | Not measured on 4K. After 20 captures: 39–40 MB with the panel open, about 6 MB when it closes |
| NFR-P7 | Installed size at most 20 MB | Installer 3.1 MB (NSIS), 4.3 MB (MSI) |
| NFR-P8 | Start to tray icon under 1 s | Not recorded |

**Reliability**

| No. | Requirement |
| - | - |
| NFR-R1 | No failure leaves a full-screen window that swallows input. `Esc` always works. |
| NFR-R2 | Without network or service the text that was read stays visible and can be copied. |
| NFR-R3 | A broken settings file never crashes the program. |
| NFR-R4 | Monitors may be plugged, moved or rescaled at any time: the layout is read at each capture, never kept. |
| NFR-R5 | Quit leaves no process, icon or shortcut behind. |
| NFR-R6 | A panic in the core is logged, not swallowed. Showing it to the person was planned and is not built. |

**Security.** The rules behind these numbers stand in [security.md](security.md).

| No. | Requirement |
| - | - |
| NFR-S1 | The picture never leaves the computer. |
| NFR-S2 | Text goes only to the chosen service, over TLS, and only when the person starts it. |
| NFR-S3 | Keys only in Credential Manager. |
| NFR-S4 | No telemetry, analytics, crash reports or automatic update check. |
| NFR-S5 | The webview has a strict content policy and no network. All traffic leaves from the core. |
| NFR-S6 | Captured pictures and texts are never written to disk. |
| NFR-S7 | No administrator rights to run, and none to install with the NSIS installer. The MSI needs them. |

**Use**

| No. | Requirement |
| - | - |
| NFR-U1 | Install, press, read: no account, no key, no settings. |
| NFR-U2 | Everything is reachable from the tray icon. There is no main window. |
| NFR-U3 | Settings is one window without tabs that needs no scrolling on a 900 px high screen. |
| NFR-U4 | The target language is right before anybody opens Settings. |
| NFR-U5 | Every error names the cause and the next step. |
| NFR-U6 | The overlay can always be left with the keyboard. |
| NFR-U7 | The panel and Settings follow the light or dark setting of Windows. The overlay has no theme: it takes its colours from the screen below. |
| NFR-U8 | Drawn text is never smaller than 10 px and always stands on an opaque background. |

**Limits set from outside**

| No. | Limit |
| - | - |
| NFR-C1 | Windows 10 from 1809 and Windows 11 only. Older versions have no `Windows.Media.Ocr`. |
| NFR-C2 | MIT licence, no ads, no account. |
| NFR-C3 | No server of our own, so it costs nothing to keep alive. |
| NFR-C4 | No key is shipped. A key in a public program is scraped within days. |
| NFR-C5 | One maintainer, no deadline: nothing that one person cannot run for free. |
| NFR-C6 | 64-bit Intel/AMD only. |
| NFR-M1, M3 | Reading and translating each stand behind a trait, so a second engine or service is an addition and the core can be tested without a screen. |
| NFR-M2 | Windows code stays in named modules. |

## Later and never

Possible, each only after its own decision: a second OCR engine for languages Windows lacks, translation history, saving the picture with its translation, offline translation with a local model, reading aloud, a list of words not to translate, macOS and Linux.

**Live mode** (a region translated again whenever it changes) would help most and costs most: it breaks "nothing runs while idle" and "capture once", so it needs its own design and its own budget.

Never: an account, sync, a server of our own, telemetry of any kind, ads or a paid tier, a key in the program, an automatic update check, or a general screenshot and drawing tool.

Milestone numbers in older decisions and comments: M1 capture, M2 reading, M3 translation, M4 showing the result, M5 settings, M6 hardening, M7 version 1.0, M8 ideas after it (not started).
