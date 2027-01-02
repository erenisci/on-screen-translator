---
summary: How the program is built - parts, the way of one capture, threads, windows, coordinates, folders, commands, and the rules no linter checks.
updated: 2027-01-02
---

# Architecture

One process: a Rust core (Tauri v2) that does everything expensive, and up to three small webviews (React) that only draw. No server, no database, no state library. The reasons stand in [decision 0001](decisions/0001-initial-architecture.md).

## The nine invariants

They bind every change. Code comments name them by number. Whoever wants to break one writes a decision first.

1. **One coordinate space.** The core counts in physical pixels of the virtual desktop, and the origin can be negative. Only `src/lib/coords.ts` converts. Names end in `_physical` or `_css`. ([0004](decisions/0004-capture-and-coordinate-model.md))
2. **Nothing runs while idle.** No timer, watcher, background task or window. The process sleeps until the shortcut. ([budgets](product.md#budgets-and-qualities))
3. **Capture once per session.** The whole desktop is taken at the shortcut, and every box is cut out of that picture. ([0004](decisions/0004-capture-and-coordinate-model.md))
4. **One request per capture**, with text only, never one per line or block. A service with a hard limit for each request gets as few as the limit allows. ([0003](decisions/0003-translation-provider-abstraction.md), [0006](decisions/0006-mymemory-keyless-default-and-block-batching.md))
5. **The picture never leaves the computer.** Nothing captured is written to disk or logged, at no log level, not for a test either. ([security.md](security.md))
6. **No telemetry and no request the person did not start.** Updates are looked for only when they press the button. ([0010](decisions/0010-update-on-request.md))
7. **Keys only in Windows Credential Manager**, only through `secrets.rs`. Never in settings, logs, messages or a webview.
8. **The frontend only draws**: no network, files or system access. Every `invoke` goes through `src/lib/ipc.ts`, and command handlers contain no logic.
9. **A failed translation never destroys the text that was read.** It stays visible and can be copied.

Four places deserve the most care: the coordinates, reading small text, matching the answers to their blocks, and the service without a key that nobody owes us ([limits.md](limits.md)). What touches picture, coordinates or windows is tried on two monitors with different scaling before it counts as done ([testing.md](testing.md#done-means)).

## The way of one capture

1. **Shortcut or tray click.** `hotkey.rs` calls `pipeline::begin_capture`. If an overlay is open, nothing happens. Holding the keys does not repeat.
2. **Capture.** `capture/monitors.rs` reads the monitor layout anew. `capture/grab.rs` copies the whole virtual desktop with GDI `BitBlt` into one buffer. An entirely black picture is taken once more after 150 ms, then reported.
3. **Overlay.** `windows_mgr.rs` opens a borderless window over the whole virtual desktop. It loads the picture through the `otr` protocol ([api.md](api.md#the-picture-protocol)).
4. **Selection.** `SelectionLayer.tsx` draws the box. `coords.ts` turns it into physical pixels, once.
5. **Read.** The core cuts the box out of the buffer, prepares it (`preprocess.rs`), reads it (`ocr/`) and joins lines into paragraphs (`ocr/assemble.rs`). See [specs/reading.md](specs/reading.md).
6. **Translate.** `translate/` detects the language, packs paragraphs into as few requests as the service allows and checks that the answers match. See [specs/translation.md](specs/translation.md).
7. **Show.** The overlay draws the translation over the original, the panel opens beside the box, or both. See [specs/overlay.md](specs/overlay.md).
8. **End.** `Esc` destroys the overlay, drops the buffer and closes the panel, unless the person keeps it open.

## Threads and windows

- **Nothing is alive while idle** except the tray icon and the registered shortcut: no window, timer or task. This is what meets the 30 MB budget. When the last window closes, the working set is trimmed (`trim_if_idle`).
- **Slow commands are `async` and move their work with `spawn_blocking`.** A plain command runs on the main thread, where half a second of translating would freeze every window and make `Esc` dead. The core itself is synchronous: HTTP is blocking (`ureq`), and so is the OCR call.
- The session lock is held while cutting and preparing (tens of milliseconds), not while reading, so `Esc` is never blocked by it.
- **A request under way cannot be called back.** `Esc` removes overlay and buffer at once, nothing more is sent, and the late answer is dropped: `Gate` in `http.rs` asks before every request, and the session id is compared before anything is stored or shown.
- **A command that builds a window is `async` too**, however quick it is: a window built on the main thread inside a command blocks WebView2 and the whole program.
- **The browser inside must not show.** Its menu is switched off by the core in overlay and panel, and by the page outside the text fields of Settings. Its keys (reload, print, save, find) are stopped by the pages (`browserHabits.ts`). The switch of WebView2 for these keys counts only from the second page a window loads, and ours load one. Loading an empty page first was tried: in one order the overlay stayed without its page.
- Worker threads have no COM apartment, so `windows_ocr.rs` keeps one process-wide with `CoIncrementMTAUsage`.
- Release builds unwind on a panic instead of aborting. An aborting tray program simply vanishes: that happened in an early end-to-end run, through an overflow in a colour sample. Unwinding keeps a panic on a worker thread to that one command.

| Window | Opens | Closes |
| - | - | - |
| `overlay` | at each capture, over all monitors | `Esc`; destroyed |
| `panel` | with a result, without taking the focus, so that `Esc` still reaches the overlay; with the focus if the screen could not be captured | `Esc` or its button; outlives the overlay only if kept open |
| `settings` | from the tray, at every start by hand, at a second start, from the panel, and if the settings were reset or no shortcut works | close or minimise; destroyed both ways, because a hidden window keeps WebView2 alive |

## Coordinates

The place where tools of this kind fail, and a fault is invisible on a single monitor.

- Every coordinate in the core is a **physical pixel, counted from the top left of the virtual desktop**. The origin is negative if a monitor stands left of or above the primary one.
- CSS pixels exist only inside a webview. `src/lib/coords.ts` converts, and nothing else does. Variables are named `_physical` or `_css`.
- A window has one scale factor, even across monitors with different scaling. The overlay uses the webview's own `devicePixelRatio`; the factor the core reports is only a fallback.
- Rectangle edges are rounded one by one and the size is taken from them. Rounding position and size separately loses a pixel at 125 % and 150 %.
- `src-tauri/app.manifest` makes the process per-monitor DPI aware (V2) from its first moment. Before that the program relied on a call at run time, which does nothing if the mode is already set: on a 125 % screen the overlay showed only the top left part, blurred.
- Do not make only the capture thread DPI aware. It was tried at 125 %: the picture came back in physical pixels while the window stayed virtual, and everything was drawn 1.25 times too large.

Background: [decision 0004](decisions/0004-capture-and-coordinate-model.md).

## When something fails

- **Work that succeeded is never thrown away.** If translating fails, the text that was read stays (invariant 9). `translate_region` rejects only if there is no text at all; a failed translation is a field in the result.
- **Errors are types.** Each module has its own error type; `error.rs` turns it into an `AppError` with a code, a message and a next step. The interface acts on the code and never reads the message. A new kind of failure gets a code.
- "No text found" is not a fault but an ordinary answer.
- A failed panel, tray or settings window is logged with `warn`.
- No error carries a key, captured text or an address ([security.md](security.md)).

## Where things are

| Path | Holds |
| - | - |
| `src-tauri/src/lib.rs` | Start, plugins, command list, first start, panic hook |
| `…/capture/` | `monitors`, `grab`, `dpi` (Windows); `geometry` (pure rectangle maths) |
| `…/preprocess.rs`, `…/ocr/` | Preparing the picture; the engine trait, the Windows engine, joining lines |
| `…/translate/` | Services, batching, language detection, `http.rs` as the only way out for text |
| `…/pipeline.rs`, `…/session.rs` | The order of the steps; picture and result in memory |
| `…/settings.rs`, `…/secrets.rs`, `…/autostart.rs` | Settings file, Credential Manager, `Run` entry |
| `…/preferences.rs` | The one way to change a setting while running: save, apply, tell every window |
| `…/ipc.rs`, `…/protocol.rs`, `…/error.rs` | The border to the webviews |
| `…/windows_mgr.rs`, `…/tray.rs`, `…/hotkey.rs`, `…/updater.rs`, `…/desktop.rs` | Windows, tray, shortcut, update, clipboard and opening links |
| `src/overlay/`, `src/panel/`, `src/settings/` | One folder per window; `src/entries/` mounts them |
| `src/lib/` | `ipc.ts` (the only `invoke`), `coords.ts`, texts, theme, text size, generated types |
| `scripts/` | End-to-end run, monitor scaling, icon |

Each window has its own HTML file in the root (`overlay.html`, `panel.html`, `settings.html`) and its own Vite entry. Tailwind 4 is configured in `src/styles/index.css`; there is no configuration file in JavaScript.

## Commands

Needed: Windows 10 1809 or newer, Node 20, Rust stable with the MSVC toolchain, Visual Studio Build Tools ("Desktop development with C++"), and a Windows language with text recognition.

| Command | Does |
| - | - |
| `npm run tauri dev` | Runs from source. Settings opens; the rest is in the tray |
| `npm test`, `npm run typecheck`, `npm run lint` | Frontend tests, types, rules |
| `npm run format`, `npm run format:check` | Prettier for code; Markdown is left out on purpose |
| `npm run build` | Frontend only |
| `npx tauri build --no-bundle` | The program without installers. With installers the signing key is needed ([deploy.md](deploy.md)) |
| in `src-tauri/`: `cargo test` | Core tests; also rewrites `src/lib/types.gen.ts` |
| in `src-tauri/`: `cargo clippy --all-targets -- -D warnings`, `cargo fmt` | Rules and format of the core |

## Rules no linter checks

- **Handlers in `ipc.rs` contain no logic**: check, hand over, map the error. Logic there cannot be tested without Tauri.
- **Lower modules do not know higher ones.** `ocr` and `translate` know nothing of `pipeline`.
- **Mathematics stays pure** and in its own file (`geometry.rs`, `assemble.rs`, `batch.rs`, `coords.ts`, `fitText.ts`, `inkHeight.ts`): highest risk, cheapest to test.
- **A trait only when a second implementation is real**, as with OCR engines and services.
- No `unwrap()` on anything that can fail while running. A panic in a tray program is a silent death.
- User texts in the core are written as `t("English", "Turkish")` at the place where the cause is known.
- A new dependency needs a reason, must not use the network by itself, and counts against the 20 MB budget.
- Comments say why, not what.
- Commit messages follow Conventional Commits (`fix(capture): …`), and the body says why. Pushed tags are never moved.
- After an update of Tauri, the `windows` crate or `image`: run the OCR tests and one capture on two monitors. They can change results without a change in our code.
