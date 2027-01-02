---
summary: "Why the default shortcut is Alt+Shift+T and not Ctrl+Shift+T, a Win combination or Ctrl+Alt+T. Saved settings are not migrated."
status: accepted
date: 2026-12-11
---

# ADR 0008: The default hotkey is Alt+Shift+T

## Status

Accepted — 2026-12-11. Resolves [TD-14](../limits.md). Applies to new installs only.

## Context

v0.1.0 shipped with `Ctrl+Shift+T`, chosen on paper as "T for translate, rare enough". It is not rare: it is every
browser's "reopen closed tab", and while the app runs a global hotkey wins, so the browser shortcut silently stops
working. The people this tool is for spend most of their time in a browser.

Candidates, checked on a Turkish Windows 11 with `RegisterHotKey` (2026-12-11):

| Combination        | Registrable | Problem                                                                                  |
| ------------------ | ----------- | ---------------------------------------------------------------------------------------- |
| `Ctrl+Shift+T`     | yes         | Browsers' "reopen closed tab"                                                            |
| `Win+Shift+T`      | **no**      | Reserved by Windows on this machine; also PowerToys Text Extractor's default             |
| `Win+Alt+T`        | **no**      | Reserved by Windows on this machine                                                      |
| `Ctrl+Alt+T`       | yes         | `Ctrl+Alt` is `AltGr`: on the Turkish Q layout `AltGr+T` types **₺**, and other layouts put letters there |
| `Ctrl+Shift+Space` | yes         | Free almost everywhere (CJK input methods aside), but nothing about it says "translate"   |
| `Alt+Shift+T`      | yes         | Word's "insert time"                                                                     |

## Decision

**`Alt+Shift+T`.** It keeps the T, it is free in browsers and on the desktop, and it does not touch `AltGr`. Word's
"insert time" is the one known collision, and a far less used one than "reopen closed tab".

**Existing settings are not migrated.** A v0.1.0 install that saved `Ctrl+Shift+T` keeps it: someone who learned a
shortcut should not find it silently gone. The default applies to new installs and to a reset settings file.

## Alternatives considered

- **Keep `Ctrl+Shift+T` and document it.** Rejected: the cost lands on people who never read documentation, and
  they cannot tell why their browser shortcut broke.
- **A `Win+` combination.** Rejected: Windows reserves more of them with every release, and `RegisterHotKey`
  refused both candidates here.
- **Migrate v0.1.0 users.** Rejected: v0.1.0 was public for one day, and changing a learned shortcut under someone
  is worse than the collision.

## Consequences

- `Alt+Shift` on its own switches the keyboard layout on machines with more than one. Windows switches only when
  `Alt+Shift` is released with no other key in between, so `Alt+Shift+T` does not trigger it.
- `scripts/e2e-smoke.ps1` presses whatever hotkey `settings.json` holds instead of assuming one.
- If `Alt+Shift+T` is taken on a machine, registration fails visibly at startup and in Settings (FR-12), as before.
