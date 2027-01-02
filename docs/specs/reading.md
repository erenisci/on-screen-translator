---
summary: "Reading the text (OCR): preparing the picture, the quirks of the Windows engine, joining lines into paragraphs, finding the source language."
status: built
updated: 2027-01-02
---

# Reading the text

Feature F5 in the code comments. Why this engine: [decision 0002](../decisions/0002-ocr-engine.md).

## What it is for

It turns the selected picture into paragraphs with positions, good enough to translate. Everything after it is only as good as this step.

## How it behaves

1. **Prepare** (`preprocess.rs`), each step only if it helps:
   - make it grey;
   - enlarge two or three times (Lanczos) if the text is estimated under 20 px high. Beyond three times nothing is gained and the cost grows with the square;
   - stretch the contrast only if the brightness range lies between 12 and 200. Below that the area is almost flat and noise would be enlarged; above it there is nothing to gain.
   - The adaptive threshold is still in the file and tested, but **not used**: it destroyed thin light text on dark ground (TD-11).
2. **Read** with the recognizer of the language fixed in Settings, otherwise with the languages of the Windows profile.
3. **Join lines** (`ocr/assemble.rs`). A line continues a paragraph only if it stands directly under its last line: at most 0.75 of the usual line height below, over at least half of the same width, of a similar size (up to 1.7 times), and with nothing in between. Lines of a paragraph are joined with a space.
   - **In between** is what the frozen picture shows (`BgraImage::parts`): another ground colour, from 6 of 255 in one channel, or a ruled line that is wider than the text. So coloured bars and cells stay apart.
   - **Columns** beside each other are read one by one, also if their lines are not level.
   - **Tables with tight rows**: if at least two short texts (at most 25 characters) beside each other stand under two others, they are entries of their own if the left one begins like an entry, or if most of them had room for the next word and did not take it. Otherwise it is the second line inside the cells.
   - Short lines (at most 40 characters) that each begin like an entry, with a capital, digit or bullet, and do not end in a comma, hyphen or semicolon, stay separate. Otherwise a menu is translated as one endless sentence.
4. **Find the language** in the text that was read, offline, with `whatlang`. It counts only from 12 letters and a confidence of 0.5. Below that the service decides ("auto").
5. **Read again** with the matching recognizer if the text is in another language than the first one and Windows has it. It costs about 35 ms. A failed second reading keeps the first. A language fixed in Settings is never questioned.

Why steps 4 and 5 exist: on a Turkish Windows the engine called an English dialog Turkish, and the translation would have been skipped. Measurements: [decision 0007](../decisions/0007-source-language-from-the-text.md).

## Quirks of the Windows engine

- It reads **with** a language. It does not recognize which one it is.
- It refuses pictures under 40×40 px. Smaller ones are padded right and below only, so that positions stay true, and with the background colour, so that no edge appears.
- It gives positions for words, not for lines. A line is the union of its words. A line wider than the selection happens and is cut to the selection.
- It reports no confidence (TD-09).
- It has a largest picture size, which it reports itself. Beyond that the person is asked for a smaller selection.
- It belongs to Windows, so a Windows update can change results. If accuracy shifts without a change here, suspect that first.

## Not part of it

Vertical scripts, handwriting, several languages in one selection (TD-05).

## Done when

`cargo test` passes on a computer with a recognizer installed; without one the OCR tests skip themselves. After every change here, compare the printed hit counts: what helps one kind of text can harm another.
