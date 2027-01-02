---
summary: "Tray, shortcut, autostart, the Settings window, the settings file with every key and default, and updating from Settings."
status: built
updated: 2027-01-02
---

# Tray, shortcut, settings, update

Features F1, F2, F3 and F9 in the code comments.

## What it is for

The program has no main window. Everything beyond the shortcut is reached from the tray icon, and Settings is opened a few times in a lifetime.

## Tray (F1)

- Left click captures. Right click opens: *Translate text on screen* with the shortcut at the right, *Settings*, *Quit*. Without a shortcut it says so there. Version and log folder stand in Settings, under About.
- The tooltip shows the active shortcut, or that there is none. The icon has one look only, and shows no language: the first design spelled a Turkish word and tied the program to one language pair. It is drawn for 16, 20, 24, 32, 40 and 48 pixels, and the tray takes the one that fits.
- A second start opens Settings in the running program: whoever double-clicks again is asking whether it runs. One made by Windows does nothing.
- The icon is made in `tray.rs` only. An entry in `tauri.conf.json` as well gave two icons.

## Start with Windows (F2)

- Off by default. A program that adds itself is rude.
- One value named `on-screen-translator` under `HKCU\…\CurrentVersion\Run`. The name must equal `productName`, because the NSIS uninstaller deletes the value by that name. A test watches over it.
- The registry is the truth, not the settings file: Task Manager or a cleaner may remove the entry.
- The entry carries the word `--autostart`. A start with it is silent: nobody asked for a window.
- At start an entry with an old path, or without the word (1.0.2 and older), is corrected. None is ever added uninvited.

## Shortcut (F3)

- Default `Alt+Shift+T` ([decision 0008](../decisions/0008-default-hotkey-alt-shift-t.md)). It is recorded by pressing it and active at once.
- The physical key counts, not the letter, so the keyboard layout does not matter.
- It needs Ctrl, Alt or Win. Anything less is refused: it would vanish from every program. Shift with a function key could be chosen up to 1.0.2; whoever has it saved keeps it until they choose another.
- If another program owns it, the old one is restored and Settings says so. If none can be registered at start, the program runs and Settings opens with a notice, also after a start by Windows.

## Settings window (F9)

- 720×560 inside, at least 600×480, and never larger than the usable screen. Places: general, translation, about, and the first view, which is also *How to use* ([site.md](../site.md)). A notice stands above them if something works less than fully.
- No save button: choices are stored at once, typed fields when they are left or on Enter. Only what changed is sent, so that two windows never undo each other ([decision 0013](../decisions/0013-settings-as-patches.md)).
- It opens by itself: on the first start with the first view; at every later start by hand; and whatever made the start, if the settings were reset or no shortcut works.
- The title bar follows the theme setting, also while the window is open.
- Minimising destroys the window. Nothing is lost, because everything is already stored.

## The settings file

`%APPDATA%\on-screen-translator\settings.json`

| Key | Default | Allowed |
| - | - | - |
| `schemaVersion` | 2 | |
| `targetLanguage` | language of Windows | language code |
| `sourceLanguage` | `null` = detect | language code |
| `hotkey` | `Alt+Shift+T` | |
| `resultDisplayMode` | `both` | `overlay`, `panel`, `both` |
| `provider` | `mymemory` | `mymemory`, `libretranslate`, `deepl`, `google`, `llm` |
| `llmEndpoint`, `llmModel` | `null` | address as below |
| `libretranslateEndpoint` | `null` = public server | address as below |
| `mymemoryEmail` | `null` | |
| `startWithWindows` | `false` | a copy; the registry counts |
| `theme` | `system` | `system`, `light`, `dark` |
| `uiLanguage` | `system` | `system`, `en`, `tr` |
| `textScale` | 100 | 100, 125, 150, 175, 200 |
| `keepPanel` | `false` | whether the panel stays after `Esc` ([decision 0012](../decisions/0012-esc-ends-the-panel-too.md)) |
| `logLevel` | `info` | read by nothing. It stays because 1.0.2 refuses a file without it |

- Addresses: `https://`, or `http://` to this computer or a private number address such as `http://192.168.1.10:5000` ([decision 0011](../decisions/0011-addresses-and-their-keys.md)). Any other is kept as typed and refused when it is used, with a message; nothing is sent. Only an empty one becomes `null`.
- An unknown `provider` is kept as well and refused when it is used: another service in its place would get text the person never meant to send there.
- Any other invalid value falls back alone; the rest stays. Unknown keys are kept when saving, so that an older version does not strip what a newer one wrote.
- A file that cannot be parsed is renamed to `settings.corrupt.json`, never deleted. A byte-order mark at the beginning is not an error: Notepad and PowerShell 5.1 write one.
- From schema 1 to 2: LibreTranslate without a server of one's own became MyMemory. Raise the number only if a key is renamed, removed or changes its meaning.
- Before a file of another schema is written over, older or newer, it is copied to `settings.v<number>.json`. A newer one keeps its number.
- Written beside it first and then swapped, so that there is never half a file. A file that another program holds open is tried again for a moment; if it stays shut, nothing is written.
- **A file that cannot be read never changes the service.** While the program runs, the last settings that were read stay in force, and a file broken by hand is replaced by them. If nothing could be read since the start, text is read and shown but not sent, until the file can be read, or the notice about a broken file was shown, or something is saved.
- Keys are not in this file ([security.md](../security.md)). A key for LibreTranslate or the AI model belongs to the address it was entered for; after a change of host, port or `http`/`https` it has to be entered again. Going back to the old address makes it valid again.

To reset: delete the file. Keys survive that; they are removed in Settings or in Credential Manager.

## Updating

*Check for updates* makes one request. If there is a newer version, *Update now* downloads the installer, checks its signature and starts it; it closes the program, installs and starts it again. A failure links to the releases page. Nothing is ever checked without the button. Reasons: [decision 0010](../decisions/0010-update-on-request.md).

## Done when

The checks for tray, shortcut and settings in [testing.md](../testing.md#by-hand) pass.
