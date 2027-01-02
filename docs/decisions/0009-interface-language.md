---
summary: "Why the interface is English and Turkish, with core texts written side by side in both languages and a typed dictionary in the webview."
status: accepted
date: 2026-12-11
---

# ADR 0009: Interface language — English and Turkish, localized where the text is written

## Status

Accepted — 2026-12-11. Resolves [TD-15](../limits.md).

## Context

Everything the app said was English. The people this tool is for are, by definition, reading a language they don't
know — the interface may well be one of them. User-facing text lives in two places: the webview (labels, the panel,
the overlay's hints) and the core (every error message and its suggested action, the tray menu, window titles,
"Test connection" results). About 45 strings in the core, about 90 in the webview.

## Decision

1. **Two languages: English and Turkish.** A `uiLanguage` setting holds `"system"` (default), `"en"` or `"tr"`.
   `"system"` follows the **Windows display language** (`GetUserDefaultUILanguage`), not the regional format;
   anything without a UI of its own gets English.

2. **The core localizes at the point of writing**, with both versions side by side:
   `t("Couldn't capture the screen.", "Ekran görüntüsü alınamadı.")`. The language is a process-wide value set at
   startup and whenever Settings change (`i18n.rs`). A test builds every user-facing error in both languages and
   fails if a Turkish one is missing or identical to the English.

3. **The webview has a typed dictionary** (`src/lib/i18n.ts`): `tr` is a `Record<keyof typeof en, string>`, so a
   missing key does not compile, and a test checks placeholders match.

4. **The language arrives with the window.** The core injects `window.__OTR_I18N__ = {lang, system}` with
   `initialization_script`, which runs before any page script — the first paint is already in the right language.
   Built only from fixed language codes; nothing user-controlled is interpolated into script.

5. **Changes apply live** in Settings, the tray menu and the Settings title. The overlay and panel pick the language
   up when next opened.

6. Language names in pickers read "own name — name in the interface language" ("Deutsch — Almanca"), the second part
   from the webview's `Intl.DisplayNames`.

## Alternatives considered

- **Message keys in `AppError`, all copy in TypeScript.** The original remediation in TD-15. Rejected: it separates
  an error's wording from the code that knows its cause, and `format!` arguments (provider name, language) would
  need a parallel parameter scheme across the IPC boundary — more moving parts for the same result.
- **An i18n library (i18next, fluent).** Rejected for two languages and ~135 strings: a dependency and a runtime for
  what a typed object does.
- **Pass the language in the URL query.** Rejected: `WebviewUrl::App` takes a path, and a query on it is not a
  documented contract; the initialization script is.

## Consequences

- Adding a third language means a third column in `t(...)` — a mechanical but wide change. At that point a key-based
  catalogue becomes worth it; two languages do not justify it.
- Log messages and `detail` stay English: they are for whoever reads the log, not the user.
