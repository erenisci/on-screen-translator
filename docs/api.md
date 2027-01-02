---
summary: The contract between Rust core and webviews - every command, event, error code, the picture protocol, and the rules when it changes.
updated: 2027-01-02
---

# Contract between core and webviews

There is no HTTP API. The webviews call **Tauri commands** and listen to **Tauri events**. The exact shapes stand in `src/lib/types.gen.ts`, which `cargo test` writes from the Rust types. They are not repeated here.

## Rules

1. The webview never touches network, files, or a secret. Each such act is a command.
2. Every position that crosses the border is in physical pixels of the virtual desktop ([architecture.md](architecture.md#coordinates)).
3. Types are defined once, in Rust. To change one: change it there, run `cargo test`, commit both files. CI fails on a stale file. The generated file is never edited alone.
4. Every command that can fail returns an `AppError`, never a bare text.
5. No command carries picture data. As base64 in JSON it would use up the 250 ms budget for the overlay.
6. In the frontend only `src/lib/ipc.ts` calls `invoke`.

## Commands

| Command | Input | Gives back |
| - | - | - |
| `get_capture_frame` | – | Desktop bounds, monitors, address of the picture, session, scale factor, and `lastRegion`: the area read last, or `null` if there is none or it does not lie completely on the monitors of this capture. The overlay uses the scale factor only if `devicePixelRatio` is unusable |
| `translate_region` | `rect` | The whole chain, a `TranslateResult`. Opens the panel if the settings or a failure ask for it |
| `retranslate` | `target` | The last capture again, in this language: no new capture, no new reading. Also serves *Try again*. The target is saved as the language of the person. If it fails while an earlier translation is there, that one stays stored and on the screen, and the failure comes back only as the answer |
| `cancel_capture`, `close_overlay` | – | Both do the same: destroy overlay and picture, and close the panel unless `keepPanel` is on ([decision 0012](decisions/0012-esc-ends-the-panel-too.md)) |
| `close_panel` | – | Closes the panel, kept or not. Without an overlay its result is forgotten; while one stands it stays for `show_panel`. `Esc` in the panel calls `close_overlay` first and this one second, because closing the panel ends the page that calls |
| `show_panel` | – | Opens the panel beside the box, with the stored result |
| `get_panel_content` | – | `PanelContent`: a result, or a fault without one if the screen could not be captured |
| `get_settings` | – | Settings, with the autostart state read from the registry. Never a key |
| `update_settings` | `patch` | Only the fields that changed ([decision 0013](decisions/0013-settings-as-patches.md)). `null` empties a field that may be empty, a missing field stays, an unknown one refuses the whole patch. Gives back the settings as stored, after invalid values were repaired, and applies them at once. A service address that cannot be used is stored as typed: ask `get_provider_status` afterwards |
| `set_hotkey` | `accelerator` | Whether it worked and which shortcut is active now |
| `set_provider_key` | `provider`, `key` | Nothing. An empty key deletes it. The key is saved for the address that is set now, so for `libretranslate` and `llm` save the address first: without a usable one it is refused with `PROVIDER_ADDRESS` or `PROVIDER_UNCONFIGURED` |
| `get_provider_status` | `provider` | `ProviderStatus`, without a request: `keyReady`; `otherKeyAddress`, if the saved key belongs to another address (empty text: address unknown); `problem`, an `AppError` if translating would fail before anything is sent |
| `clear_provider_key` | `provider` | Nothing |
| `test_provider` | `provider` | Translates "Good morning" for real and names the failure. Never uses text from the screen |
| `set_autostart` | `enabled` | The state read back from the registry, not the wish |
| `list_ocr_languages` | – | What Windows can read on this computer now. An empty list is an answer, a failure is not |
| `check_update` | – | One request to GitHub Releases; `version` only if it is newer |
| `install_update` | – | Installs what the last check found. On success the program ends here |
| `copy_to_clipboard` | `text` | Nothing |
| `open_settings` | `place`, optional | Opens Settings or brings it to the front, at `start`, `general`, `translation` or `about`. Without a place: general, or where it stands. Ends the overlay, leaves the panel |
| `get_settings_place` | – | Where the page begins. Asked once, when it starts |
| `close_settings` | – | *Done* in the first view |
| `open_log_folder` | – | Nothing |
| `open_external` | `url` | Opens only addresses on the list `EXTERNAL_ALLOWLIST` in `ipc.rs`, then ends an open capture, which would hide them |
| `get_app_info` | – | Version, shortcut, and as whole `AppError`s the reasons why something works less than fully |
| `quit_app` | – | The same way out as in the tray menu |

**A failed translation is a result, not a rejection.** `translate_region` rejects only if there is no text to show. Otherwise `error` is set and the text that was read stays in `fullSource` (invariant 9).

`lines` is empty after an error, for text already in the target language, if the paragraphs could not be matched (`alignmentOk: false`), and in panel-only mode.

If the capture ends while it is being translated, `translate_region` rejects and nothing is stored or shown. `retranslate` does the same when nothing shows its result any more. By then the window that asked is gone.

`confidence: null` means unknown, never low (TD-09).

**Permissions.** Our own commands need none. Of Tauri's own functions the windows may use only `listen` and `unlisten`, the panel also dragging and maximising (`src-tauri/capabilities/`). Anything else, such as closing or resizing a window from the page, is refused until it is added there and in the test in `windows_mgr.rs`.

## Events

| Event | Content | Who listens |
| - | - | - |
| `otr://progress` | Step and time. Only the step `translate` is sent | Overlay. It shows a note after 300 ms |
| `otr://result` | `TranslateResult`, whenever a panel shows a new one | Panel, and the overlay while it shows a result, so that both say the same. The panel also asks once with `get_panel_content`, because it may still be loading when the event comes |
| `otr://settings-changed` | `Settings`, after every change, whatever made it | Every open window |
| `otr://settings-place` | `SettingsPlace` | Settings, when it is open already |
| `otr://panel-fault` | `AppError`, when a capture cannot start | Panel |
| `otr://panel-closed` | – , when the panel was closed in any way while the overlay stands | Overlay. It then shows its result bar |

The interface language is not an event: the core puts `window.__OTR_I18N__` into each window before any script runs, so the first picture is already in the right language ([decision 0009](decisions/0009-interface-language.md)).

## Errors

An `AppError` has `code`, `message`, and optionally `action` (what to do), `remedy` (the one button that helps), `actionUrl`, and `detail` for the log. Message and action are in the interface language.

| Code | Means |
| - | - |
| `CAPTURE_FAILED` | No picture, a black picture, or a selection that cannot be used |
| `NO_TEXT_FOUND` | Nothing to read there. An ordinary answer |
| `OCR_LANG_MISSING` | Windows cannot read this language |
| `OCR_FAILED` | The engine failed, or the selection is too large for it |
| `PROVIDER_UNCONFIGURED` | Key, address or model name is missing, or the server wants a key and the saved one belongs to another address |
| `PROVIDER_ADDRESS` | The address in Settings cannot be used. Nothing was sent ([decision 0011](decisions/0011-addresses-and-their-keys.md)) |
| `PROVIDER_AUTH` | The service refused the key |
| `PROVIDER_RATE_LIMIT` | Too many requests, or the allowance is used up |
| `PROVIDER_UNAVAILABLE` | No connection, unusable answer, or language pair not offered |
| `UPDATE_FAILED` | Check, download or signature failed. Links to the releases page |
| `INTERNAL` | Anything else |
| `SETTINGS_CORRUPT` | The settings file could not be read. Nothing was sent. Also as a reason in `get_app_info` |
| `HOTKEY_CONFLICT` | No shortcut works. Only as a reason in `get_app_info` |

The core decides the button, because it knows the cause. The page only draws it.

| `remedy` | For |
| - | - |
| `open_settings` | Key, address or model name missing, unusable or refused; allowance used up |
| `try_again` | No connection, service busy, unusable answer |
| `open_language_settings` | Windows cannot read this language |
| `change_shortcut` | No shortcut works |
| none | Everything else: no text, box too large, language pair not offered, capture failed, settings reset |

## The picture protocol

On Windows the address is `http://otr.localhost/frame/<session>`; the core builds it, the frontend never does. It answers with the frozen picture from memory as **BMP**, because encoding a PNG of a whole desktop would cost 200 ms and more. `/crop/<session>` gives the last selection and exists for checking coordinates while developing. Both answer 404 once the session has ended and are never cached. This must never become a general file server.
