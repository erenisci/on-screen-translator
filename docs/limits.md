---
summary: "Known limits and accepted debt, by TD number: what it is, why it was accepted, what it costs, and when to change it. Code comments use these numbers."
updated: 2027-01-02
---

# Known limits

Costs that were accepted knowingly. Numbers are never reused. Faults that should simply be repaired stand in [status.md](status.md), not here.

## In force

**TD-01: one OCR engine.** Only `Windows.Media.Ocr`. It adds no bytes and is fast; Tesseract would add 10–15 MB per language to a 20 MB budget ([decision 0002](decisions/0002-ocr-engine.md)). Languages Windows lacks cannot be read, and accuracy on decorated or game text cannot be tuned. **Text 8 px high is a hard floor**: nothing was recognized at that size, even enlarged three times. The way out is a second engine behind the `OcrEngine` trait, as an optional download.

**TD-02: the default service owes us nothing.** The first run depends on MyMemory's free tier. The service planned first, the public LibreTranslate server, stopped answering without a key before the feature shipped. Eased by an optional email address (50,000 instead of 5,000 characters a day), an error text that says exactly this, and four other services one setting away. `tests/translate_live.rs` asks the real service before a release.

**TD-03: no code signature.** A certificate costs money every year and the project has no income. A tray program with a global shortcut and screen capture looks like a keylogger to a scanner, so SmartScreen warns and antivirus programs may quarantine it. The README says so openly. Trying to get around the detection is ruled out. Whether to buy a certificate is the maintainer's decision.

**TD-04: windows are created for each capture.** A WebView2 kept alive would break the 30 MB idle budget. The price, measured on 2 January 2027: about 220 ms per capture. The first picture comes after 465–526 ms, and after about 250 ms when another window of the app already holds the browser engine. So NFR-P1 is missed. The way out would be to keep the overlay hidden for a few minutes after use. That needs memory and a timer, against the rule that nothing runs while idle, so it waits until people find the program slow.

**TD-05: one source language per capture.** A selection with two languages translates one of them badly. Detecting per paragraph would mean more requests.

**TD-06: placing depends on the service keeping the segments.** If the number of answers differs from the number of paragraphs, nothing is drawn in place and the panel shows everything: a translation on the wrong button is worse than none. Translating whole paragraphs makes this rare. DeepL, Google and LibreTranslate take lists; MyMemory gets one text joined with line breaks, so it remains the weak one.

**TD-07: exclusive fullscreen is best effort.** Games and protected video can refuse the capture. An all-black picture is taken once more after 150 ms and then reported as such, with the advice to use borderless windowed mode. A picture that is black on only one monitor is not noticed.

**TD-08: release steps by hand.** Raising the version in three files, writing the changelog and publishing the draft are manual. Automating them pays off only with a regular rhythm.

**TD-09: no confidence value.** The Windows engine reports none, so `confidence` is always `null` and nothing is ever marked as uncertain. Inventing a number would make the mark lie in both directions. A wrong reading therefore looks as sure as a right one.

**TD-11: the gain of pre-processing is unproven.** With rendered test text, 11 px was read equally well with and without it (3 of 3 words) and 8 px not at all either way. Rendered text is cleaner than a real screen, so the test may be blind to the case it was built for. What is proven is harm: the adaptive threshold turned one light line on a wide dark area into nonsense and was taken out of the chain on 2026-12-08. A harder test picture (resampled, blurred) would settle it.

**TD-12: capture time on very large desktops.** 47–74 ms for 3840×1080 in a release build. Two 4K monitors have four times the pixels: 200–300 ms by extrapolation, not measured. If that is too slow: force the alpha channel while writing the BMP instead of in a pass of its own, capture only the monitor under the pointer, or use DXGI Desktop Duplication, which needs its own decision.

Without a number, but met by people:

- The shortcut does not arrive while a window with administrator rights has the focus. Windows blocks it; running the program elevated is ruled out.
- Cells and columns are told apart by their distance and the colours and lines between them ([reading.md](specs/reading.md)). A table without lines, colours or capitals, whose entries fill their columns, can still be joined. Vertical scripts and handwriting are not supported.
- Icons are sometimes read as letters.
- An update of the `.msi` version leaves its installer in the temporary folder of Windows until Windows clears it.

## Resolved

| No. | Was | Now |
| - | - | - |
| TD-10 | The recognizer's language was taken for the language of the text | Detected from the text, [decision 0007](decisions/0007-source-language-from-the-text.md) |
| TD-13 | IPC types written by hand in two languages | `cargo test` generates `src/lib/types.gen.ts`; CI fails if it is stale |
| TD-14 | `Ctrl+Shift+T` took "reopen closed tab" from browsers | `Alt+Shift+T`, [decision 0008](decisions/0008-default-hotkey-alt-shift-t.md) |
| TD-15 | Interface in English only | English and Turkish, [decision 0009](decisions/0009-interface-language.md) |
