---
title: "ADR 0006: MyMemory as the keyless default, and translation by block"
discipline: code
status: Accepted
date: 2026-12-08
---

# ADR 0006: MyMemory as the keyless default, and translation by block

## Status

Accepted — 2026-12-08. Answers [PRD Q1](../../product/prd.md#open-questions) and amends
[ADR-0003](0003-translation-provider-abstraction.md) (default provider; the "one request per capture" invariant).

## Context

[ADR-0003](0003-translation-provider-abstraction.md) named LibreTranslate as the keyless default and left the real
question open: is any keyless provider reliable enough for a first run ([TD-02](../../project/tech-debt.md))?
Building M3 answered part of it by measurement (2026-12-08):

- **libretranslate.com no longer serves keyless requests.** Every call answers
  `{"error":"Visit https://portal.libretranslate.com to get an API key"}`. The planned default could not translate a
  single word. Shipping it would have made the zero-config path ([NFR-U1](../../product/requirements-nfr.md#usability))
  fail on the user's first capture — the worst possible moment.
- **MyMemory (api.mymemory.translated.net) works with no key or account.** It is a documented public API, returns
  neural MT, auto-detects the source (`langpair=autodetect|tr`), and preserves `\n` between segments.
- **MyMemory rejects any query over 500 characters** (`QUERY LENGTH LIMIT EXCEEDED. MAX ALLOWED QUERY : 500
  CHARS`; 480 Turkish characters, ~960 bytes, are accepted — the limit is characters). Its free allowance is about
  5,000 characters a day per IP, 50,000 when the request carries a contact email (`de=`).
- **It answers errors as HTTP 200** with the message in `translatedText`, and its `responseStatus` is sometimes a
  number and sometimes a string.

Separately, the plan was to translate **per OCR line** and map segments back onto line boxes (FR-42, F7). Real
captures show why that is wrong: a sentence wrapped over three lines becomes three fragments, each translated
without the others, and alignment then depends on the provider keeping line breaks it has no reason to keep
([TD-06](../../project/tech-debt.md)).

Options for the default:

- **A. Keep LibreTranslate, require a key.** Kills zero-config.
- **B. An unofficial Google endpoint.** Rejected in ADR-0003 for good reasons that still hold.
- **C. MyMemory.** Keyless and documented; a real per-request cap and a modest daily allowance.
- **D. Ask on first run.** Honest, but it puts a decision in front of someone who just wants to read a dialog.

## Decision

1. **MyMemory is the keyless default.** LibreTranslate stays as a provider for self-hosted servers (with an
   optional key), alongside DeepL, Google and any OpenAI-compatible endpoint. Settings offers an optional email
   for MyMemory, sent to MyMemory only, that raises the allowance tenfold. A settings file written by an earlier
   build that relied on the old default (`provider: "libretranslate"` with no server configured) is migrated to
   MyMemory (schema v2); one with its own server keeps it.

2. **The unit of translation is the OCR block (paragraph), not the line.** Lines `assemble` groups into a block
   are joined with a space and translated as one segment; the translation is drawn over the union of the block's
   line boxes, sized from the block's average line height. Alignment is then "one segment per paragraph", which
   every provider honours far more reliably than "one segment per line".

3. **Invariant 4 is refined, not dropped.** *One outbound request per capture* holds for every provider whose
   request can carry a whole capture — DeepL, Google, LibreTranslate and LLM endpoints always send one. For a
   provider with a hard per-request cap, segments are packed greedily into **as few requests as the cap allows**,
   in order; a paragraph longer than the cap alone is split at sentence boundaries and rejoined. Every request is
   text only. It is never one request per line or per block. An ordinary capture (under ~480 characters) is one
   request on every provider.

4. **A count mismatch is never guessed at.** If any request returns a different number of segments than it
   carried, the whole capture falls back to the panel (`alignmentOk: false`) with the provider's full output.

5. **"Already in the target language" from the provider counts.** MyMemory answers a same-language pair with a
   403 "PLEASE SELECT TWO DISTINCT LANGUAGES"; that, and any answer identical to its input, is treated as FR-43
   rather than shown as an error or drawn over itself.

## Consequences

**Easier**

- The first capture after install translates, with no account, no key and no decision.
- Paragraph-level translation reads as prose, and alignment failures become rare rather than routine.
- Provider code is small and uniform: each builds an `HttpRequest` and parses an `HttpResponse`, so all of it is
  tested against recorded responses with no network ([testing-strategy.md](../../quality/testing-strategy.md)).

**Harder**

- **The default now depends on MyMemory**, a third party that owes us nothing. That is still
  [TD-02](../../project/tech-debt.md) — narrowed, not closed. `tests/translate_live.rs` (`#[ignore]`d) checks it
  against the real service before a release.
- **The daily allowance is small.** ~5,000 characters is a few dozen captures. Heavy users hit
  `PROVIDER_RATE_LIMIT`, whose message tells them to add an email or switch provider.
- **Captured text travels in a URL query string** for MyMemory (it is a GET API). Nothing on our side logs URLs:
  `HttpRequest`'s `Debug` prints the host only and transport errors carry an error kind, never the URL — both
  tested.
- **In-place translation covers a paragraph, not each line.** For a menu or a list, `assemble` decides what a
  block is; if it groups items that should be separate, they are translated as one string.

**At scale**

Nothing about this grows with users: each install talks to MyMemory from its own IP, inside the free tier. The
risk is the service changing terms or disappearing, and the answer is already built — four other providers behind
the same trait, one setting away.
