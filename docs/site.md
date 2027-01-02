---
summary: Windows, places, states, commands, flows and settings of version 1.1; "(new)" marks every change against 1.0.2. Open it before building or testing anything a person sees.
updated: 2027-01-02
---

# Windows, commands and flows, version 1.1

Describes version 1.1. Limits come from [frame.md](frame.md). Quoted texts say what must be said; the writer words them, in English and Turkish.

## The work in steps

1. Somebody meets text they cannot read, inside another program. 2. Shortcut. 3. Drag. 4. Read in the same place. 5. Sometimes copy, sometimes another language. 6. `Esc`, and they are back in their program with nothing left on the screen.

Two rules follow, and everything below serves them:

- **Esc means: back to my work.** One press, from any state, and everything that belongs to the capture is gone, unless the person asked to keep the panel. (new)
- **What changes often stands at the result, what is chosen once stands in Settings.** Language, text size and "keep open" are changed at the result and remembered.

Kind of program: helper in the tray. Smallest entry, most used: the shortcut. The program looks after nothing that belongs to the person; its settings are one readable file.

## Where what is decided

| Thing | Overlay | Panel | Tray | Settings |
| - | - | - | - | - |
| Start a capture | - | - | click, menu | - |
| Target language | follows the panel (new) | **yes, remembered (new)** | - | yes, the same value |
| Text size | `+` `-` | A- A+, `+` `-` (new) | - | yes, the same value |
| Keep the panel open | - | **yes, remembered (new)** | - | - |
| Copy | `Ctrl+C` (new), bar (new) | buttons, `Ctrl+C` (new) | - | - |
| Shortcut, where the result appears, service, source language, theme, app language, start with Windows | - | - | shows the shortcut (new) | yes |
| Update, log folder (new), how to use, quit | - | - | quit | yes, About |

## Windows

### Overlay
Purpose: choose the text, read the translation in its place. Covers all screens, always in front, has the keyboard.

| State | What is there | Ways on |
| - | - | - |
| Waiting for a box | Frozen screen, undimmed, thin frame. Hint **on every screen** (new; was the main one only). If an area was read before: its thin outline (new) | drag, `Enter` (new), `Esc`, right click (new) |
| Drawing | Box. Nothing outside it changes, in this state and in every other (new; was a light scrim). No size in pixels: nobody translating needs it (new) | release; a box under 8 x 8 px is a slip, back to the state before |
| Working | After 300 ms "Reading..." / "Translating...", with "Esc to cancel" (new) | `Esc`, right click |
| Result on the text | Translation over the original. Hint for the next steps, on the screen of the box | drag again, `Ctrl+C` (new), `+` `-`, `Esc` |
| Result, no panel open | as above, with the **result bar** (new): languages, *Copy*, *Show panel* | the same, and the bar |
| Result only in the panel | Box and a note "The translation is in the panel." | panel |
| Already in that language | Note "This text is already in Turkish." | drag again; choose another language in the panel |
| No text found, box too large, unreadable | Note: what happened, what to do | drag again |
| Reading language missing | Note with the button *Open Windows language settings* (new) | button closes the overlay, then opens Windows |
| Translation failed | Box only. Message, buttons and original stand in the panel, which always opens then. Said once, not twice (new) | panel |

- Notes and the bar stand under the box, above it when there is no room, and always completely on the screen of the box (new). In 1.0.2 a message at the lower edge cannot be read.
- A single click on a finished result does nothing (new). It used to wipe the translation. The old result goes when a new box is really being drawn.
- The overlay draws whatever the newest result is, also when the language was changed in the panel (new), except in "In a panel only".

### Panel
Purpose: read at ease, copy, change the language. Small, frameless, in front, beside the box; opens without taking the keyboard.

Order from top: **header** with languages "English → [Turkish v]" (the target is the select itself; its row at the bottom goes) (new), *Keep open* (new), *Close*. **Translation** with *Copy*. **Original** with *Copy*. **Foot**: A- A+.

| State | What is there |
| - | - |
| Result | Everything above |
| Language being changed | Old text stays, "Translating...", select locked |
| Already in that language | Sentence, original, language select |
| Translation failed | What happened, what helps, **one button** (new), original with *Copy* |
| Language change failed | The earlier translation stays, message with button above it |
| The screen could not be captured (new) | Message in the middle of the main screen, with the keyboard, *Close*. In 1.0.2 nothing at all happened |

The button fits the fault (new): no key, key refused, allowance used up → *Open Settings* (place Translation). No network, service busy, unusable answer → *Try again* (the text already read, one request). Language pair not possible → none, the language select is there.

**Keep open** (new), off at first. Off: the panel belongs to the capture and goes with it. On: it stays after `Esc`, and the next result appears in it where the person put it, without moving or resizing it. Remembered, so whoever likes the panel of 1.0 sets it once.
Not kept open, it goes with `Esc`, with *Close*, or when a new box brings no readable text. After *Open Settings* it stays, so that the text is not lost and *Try again* can be pressed.

If the language of the original is not known, the header says "Unknown language → Turkish", not "Detected" (new).

### Tray
Always there. Left click: capture. Right click: menu. Pointing at it: name and shortcut.
Menu (new order): **Translate text on screen** with the shortcut at the right (new) · *Settings* · line · *Quit*. Version and log folder move to About (new). Without a registered shortcut the menu and the tip say so.

### Settings
Purpose: choose once. 720 x 560 inside, smallest 600 x 480 (new). **Side list with three places** (new), one visible at a time, none scrolls at normal Windows text size, in either language, with any service. Fits a 1920 x 1080 screen at 150 % (1280 x 672 usable). Everything works at once, no "apply". Minimising or closing leaves the program in the tray.

Opens at General. Opened from a fault, it opens at the place that solves it (new). Opened a second time, it comes to the front and goes to that place.

| State | What is there |
| - | - |
| Loading, file not readable | short text; the message "settings were reset" stands above the places |
| No shortcut registered | message above the places, and on the row Shortcut |
| Something could not be saved | message above the places, the control shows what is really in force |
| Changed elsewhere (new) | panel or keys changed size, language: the open window shows it at once and never writes an old value back |

### Start, the first view
The same window without the side list, at the first start; later from About → *How to use* (new). See "First start".

## Settings, grouped and in order

**General** (new grouping)

| Setting | Control | Default |
| - | - | - |
| Translate into | select | language of Windows' regional format |
| Shortcut | key field, records the press. Conflict named on the row. A key without Ctrl, Alt or Win is refused while recording, with the reason (new) | Alt+Shift+T |
| Show translation | select: on the text and in a panel · on the text only · in a panel only | on the text and in a panel |
| Text size | select 100 to 200 % | 100 % |
| Theme | three side by side: System, Light, Dark | System |
| App language | select: Same as Windows, English, Türkçe | Same as Windows |
| Start with Windows | switch | off |

**Translation**

| Setting | Control | Default |
| - | - | - |
| Service | select of five | MyMemory |
| its fields, only for the chosen service | MyMemory: email. DeepL, Google: key. LibreTranslate: server address, key. AI model: server address, model, key | empty |
| Connection | *Test connection*, not shown for MyMemory, which has nothing to set up (new) | - |
| Text on screen is in | select | Detect automatically |
| Readable languages | list of what Windows can read, *Add a language* | - |

Removing a saved key cannot be undone: the button asks once, in its own place ("Remove the key?") (new).

**About**: name, version, *Check for updates* / *Update now* · *How to use* (new) · *Source code* · *Open log folder* (new) · what is sent and what is not · *Quit*.

Not settings, on purpose: history, sounds, colours of the box, panel position, second shortcut, log level.

## First start (new)

Installed, and Windows hides the tray icon. So the window opens by itself, once, and something real happens within a minute:

1. **Translate into** [select], already filled.
2. **Try it here**: "Press Alt+Shift+T, then drag a box around this sentence." Under it one plain sentence in another language: English, or Spanish when the target is English. Nothing is simulated, it is the real capture over this window.
3. **Where it lives**: beside the clock, behind ^; [switch] Start with Windows.
4. One line: the picture never leaves this computer, the text that was read goes to MyMemory to be translated.
5. *Done* closes the window. *All settings* opens General.

If the shortcut is taken, line 2 shows the key field and the reason instead.

Started by hand later (Start menu), the program opens Settings, so that a start is visible; started by Windows, it stays silent (new). If the shortcut cannot be registered at any start, Settings opens with the message (new).

## Commands

| Command | Where | Key | Not possible when |
| - | - | - | - |
| Translate text on screen | tray click, tray menu | Alt+Shift+T, changeable, everywhere | a capture is open (nothing happens); a program run as administrator has the keyboard |
| Cancel / close | overlay; *Close* in the panel closes the panel only | `Esc`; right click on the overlay (new). In the panel `Esc` closes panel and overlay (new) | never |
| Same area again (new) | overlay | `Enter`, before a box is drawn | nothing read since the program started, or that area is no longer on a screen |
| Copy translation | panel, result bar (new) | `Ctrl+C` in overlay and panel, if no text is selected (new) | no translation: copies the original and says so |
| Copy original | panel | `Ctrl+Shift+C` (new) | nothing read |
| Translate into ... | panel, Settings | `Tab` to the select | while translating |
| Larger / smaller text | panel, overlay, Settings | `+` / `-`, in the panel too (new) | at 200 % / 100 % |
| Keep open (new) | panel | `Tab`, `Space` | - |
| Show panel (new) | result bar | `Tab`, `Enter` | panel is open |
| Try again (new) | panel | `Tab`, `Enter` | while translating |
| Settings | tray menu, fault messages (new), second start | - | - |
| Check for updates, Open log folder, How to use | Settings, About | - | while checking |
| Quit | tray menu, About | - | - |

Copy is answered where it happened ("Copied", 1.2 s). Right click opens no browser menu in any window, and `Ctrl+P`, `Ctrl+S`, `Ctrl+R`, `F5` do nothing (new): *Save as* and *Print* could put the frozen screen on the disk. Text fields of Settings keep their menu for pasting.

## Flows

- **Read** (the one that counts): shortcut, drag, read, `Esc`. 3 actions. 1.0.2 needed 4, the last one a click on the panel's X. Text Extractor and a translation site: 6 or more.
- **Copy**: shortcut, drag, `Ctrl+C`, `Esc`.
- **The next line in a game or film**: shortcut, `Enter`, read, `Esc`. No mouse.
- **Other language**: choose it in the panel; panel and overlay change together, the next capture uses it too. One request.
- **Several places on one screen**: drag again, as often as needed, without the shortcut.
- **Wrong source language**: Settings → Translation → *Text on screen is in*, then capture again. Rare, stays there.
- **No network**: panel says so, original can be copied; *Try again* when it is back.
- **Allowance used up**: panel says so, *Open Settings* leads to the email field; *Try again* in the panel that stayed open.

## Keyboard and screen reader

- Without a mouse everything works except drawing the first box; after one box, `Enter` repeats it. Until arrow keys can draw, Windows' mouse keys are the way.
- Overlay: the state is announced ("Translating", result text, faults) without moving the focus (new). Result bar reachable with `Tab`.
- Panel: new results and "Copied" are announced (new). `Alt+Tab` reaches it. Order: language, keep open, close, copy, copy, sizes.
- An open select takes the first `Esc` for itself; the second closes.
- Side list: arrows change the place, `Tab` goes into it. Theme: arrows, one stop (new). Focus always visible, also in the contrast themes of Windows, where switch and selected theme must stay visible (new).
