---
title: "ADR 0007: The source language comes from the text, not the OCR recognizer"
discipline: code
status: Accepted
date: 2026-12-08
---

# ADR 0007: The source language comes from the text, not the OCR recognizer

## Status

Accepted — 2026-12-08. Builds on [ADR-0002](0002-windows-ocr-first.md) and [TD-10](../../project/tech-debt.md).

## Context

`Windows.Media.Ocr` does not detect a language; it recognizes *with* one
([TD-10](../../project/tech-debt.md)). With no language chosen it uses the first of the user's profile languages
that has a recognizer. The first end-to-end run on a Turkish Windows (2026-12-08) made the consequences concrete:

1. **An English dialog came back as `source_lang: "tr"`.** Fed to the same-language check (FR-43), that would have
   skipped the translation entirely — the app would have shown English text to a Turkish reader and called it done.
   This is the default situation on every non-English Windows, which is most of the people this tool is for.
2. **The Turkish recognizer misreads English.** "in use" came back as "in üşe". Latin script mostly survives a
   wrong recognizer; not entirely.

## Decision

1. **Detect the language of the recognized text, offline, with `whatlang`.** It is pure Rust, needs no network
   and no model download, and runs in microseconds. A result counts only at **confidence ≥ 0.5 and at least 12
   letters**. Measured (2026-12-08): two-sentence dialogs score 0.69–1.0; short labels ("Open file", "Cancel",
   "Kaydet ve kapat") score 0.03–0.19. whatlang's own `is_reliable()` is stricter and rejected a plain English
   two-sentence dialog at 0.88 — exactly the case this ADR exists for — so it is not used.

2. **Below that bar, the provider decides.** The source is sent as "auto" (`autodetect` for MyMemory, omitted for
   DeepL and Google). A short UI string is never guessed at, because a wrong confident guess is the dangerous
   case: it can make FR-43 skip a translation the user needed.

3. **Re-read with the right recognizer when one is installed.** If the text is confidently in a language other
   than the recognizer's, and this machine has a recognizer for that language, the **same pre-processed image** is
   recognized once more with it (`ocr::recognize_best`). About 35 ms, only on a mismatch, never a second screen
   capture (invariant 3). A failed second pass keeps the first.

4. **An explicit choice is never second-guessed.** If the user sets "Text on screen is in" in Settings, that
   language is used for OCR and for translation, and neither detection nor the re-read runs.

## Consequences

**Easier**

- The app works on a non-English Windows without configuration, which is the case it most needs to handle.
- When English (or another) OCR is installed, it is used automatically for text in that language.

**Harder**

- **Another dependency** (`whatlang`, ~400 KB in the binary).
- **Detection can be wrong on short or mixed text.** The confidence floor keeps it to "unsure" rather than "wrong"
  in every case measured, and "unsure" costs nothing but a provider-side detection.
- **The re-read only helps if the recognizer is installed.** A Turkish Windows without English OCR still reads
  English with the Turkish recognizer. Settings lists what Windows can read and links to the place to add more.

**At scale**

Per-capture, offline, constant cost. Nothing grows.
