---
summary: "Overlay and panel: freezing, drawing the box, placing and fitting the translation over the original, colours, text size, the result window."
status: built
updated: 2027-01-02
---

# Overlay and panel

Features F4, F7 and F8 in the code comments.

## What it is for

The person reads the translation where the words were, because the place tells which button or line it belongs to. The panel beside it holds the same text for copying.

## Choosing the area (F4)

- The frozen picture appears undimmed with a thin frame at its edge. A darkened screen makes its text harder to read. From 1.1 nothing outside the box is dimmed in any state; the frame (3 px yellow between two ink lines, [design.md](../design.md#5-components)) carries it alone. 1.0.2 still draws a scrim while a box exists.
- Under 8×8 physical pixels nothing happens (FR-25).
- A new drag clears the last result. While a capture is being worked on, no new box can be drawn.
- A note with the step ("Reading", "Translating") appears only after 300 ms: on a fast capture it would only flicker.
- `Enter`, before a box is drawn, reads the same area as last time. It is remembered in memory only, and offered only while it lies completely on the monitors.
- `Esc` and a right click close the overlay in every state, and the panel with it unless it is kept open. `+`, `=` and `-` change the text size while a result is visible.

## Drawing the translation (F7)

One opaque box per paragraph, at least as large as the original, so nothing of it shows through.

- **Colour.** The background is sampled from the frozen picture on a ring just outside the text, at a distance that follows the height of one line. From 1.1 the text is black or white, whichever has more contrast with that background, and there is no line around the box: the selection frame shows where the translation is. Without a sample: ink ground, white text. 1.0.2 decides by brightness (limit 140 of 255), which falls to 1.6 to 1 on bright green, and draws a thin ring.
- **Size.** It starts from the height of the original line, not of the paragraph. OCR measures ink: a line with letters below the baseline is taller than one without, so the factor is 1.03 or 1.33. Both are measured on Segoe UI, which draws the translation: equal ink looks equally large. Each line is measured a little differently, so the middle size of all blocks within 35 % counts: the entries of a menu get one size. In the same way, left edges within 6 px become one edge. The letters start where those of the original start.
- **Fitting**, in this order: use the empty ground at the right (`room`: same colour, nothing in it, not beyond the selection); shrink down to 10 px; wrap and grow downwards by up to three source lines; cut with "…" and show the full text on hover. Words are never broken. A word wider than its block makes the letters smaller.
- **Three layers.** First what hides the originals, then the grounds of the translations, then all letters. Some boxes are reported up to 4 px off, so the picture is asked how far the letters really reach. So no original shows beside a translation that moved, and no ground cuts letters. A ground ends where its bar or cell ends.
- **Collisions.** Boxes are placed from top to bottom. One whose letters would be covered by one above it moves down; texts beside each other never move each other.
- **Text size above 100 %** starts larger, never falls below 80 % of the wanted size unless a single word would not fit, and may use half of the extra size as extra width, up to the next original in the row.
- If paragraphs and answers do not match, nothing is drawn and a note points to the panel (TD-06).

The limit of three lines and moving boxes downwards were chosen on paper and not tested against many real screens.

## The panel (F8)

- It stands beside the selection, 16 px away: right if there is room, otherwise left, below or above, always fully on the same monitor.
- Its size follows the text: 460 px wide, 560 for more than 400 characters, at every text size; as high as the texts need, up to 85 % of the monitor. The height is estimated from average letter widths before the window opens (`result_panel_size`); what does not fit scrolls. A− and A+ do not resize an open panel.
- It opens **without the focus**, so that `Esc` still closes the overlay, and is raised above an overlay that was opened later. Before that was done, the second translation stood in a hidden panel.
- It shows source and target language, both texts with copy buttons, a list to translate into another language, and A− / A+. Only the two texts grow with the text size.
- It goes with its capture: `Esc` ends both. With *Keep open* (`keepPanel`) it stays, and the next result goes into it without moving or resizing it ([decision 0012](../decisions/0012-esc-ends-the-panel-too.md)). `Esc` pressed in the panel itself closes it in any case.
- Closed by its cross while the overlay stands, it can be opened again from the result bar. The result is forgotten when neither shows it.
- A panel that is not kept is taken off the screen before the next capture, or it would be photographed and read.
- **If the screen cannot be captured**, the panel says so in the middle of the main screen, with the keyboard, because there is no overlay to say it on.
- Another language chosen in it becomes the language of the person. If translating again fails, the old translation stays and the error stands beside it.
- **It also opens in the mode "on the text only"** if a translation failed or could not be placed: no capture ends with nothing on the screen.

## Not part of it

Window or freehand selection, a magnifier, drawing tools, saving the picture, editing the text, history, pinning.

## Done when

The checks for overlay and panel in [testing.md](../testing.md#by-hand) pass on two monitors with different scaling.
