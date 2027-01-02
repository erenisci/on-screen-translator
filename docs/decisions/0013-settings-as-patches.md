---
summary: "Why windows send only the settings that changed, and why one function in the core reads, changes and writes the file under one lock."
status: accepted
date: 2027-01-02
---

# ADR 0013: Settings are changed as patches

## Status

Accepted, 2027-01-02. Replaces the command `save_settings`.

## Context

Up to 1.0.2 a window sent all settings back to change one. Settings and panel can be open together, so each wrote back the old values of the other. With 1.1 the panel changes more by itself (text size, *Keep open*, language), which would have made this common. The core too wrote the file from several places.

## Decision

1. A window sends only the fields that changed (`update_settings`). `null` empties a field that may be empty, a missing field stays, an unknown field or a wrong kind of value refuses the whole patch.
2. Every change of the file goes through `settings::update`: read, change, write, under one lock. There is no other function that saves.
3. Every change while the program runs goes through `preferences::change`, which also applies it (tray, titles, title bar) and sends `otr://settings-changed` to every window.

## Alternatives

- **All settings with a version number**, refused when outdated. The window would have to ask the person about a conflict that means nothing to them.
- **One command per setting.** About fifteen commands that do the same.

## Consequences

- The file is read again at every change. It is small, and nobody changes settings in a loop.
- The window does not hold the truth: it shows what the event says.
