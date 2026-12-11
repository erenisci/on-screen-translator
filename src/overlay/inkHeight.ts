/**
 * OCR line boxes are measured from ink, not from the font's line box. A line
 * with descenders ("Press E to open your inventory") spans ascender to
 * descender; a line without ("Error code: 0x80072EE7") spans only the cap
 * height, about 30% less. Sizing both with one factor draws the second in
 * visibly smaller type.
 */

/** Font px per px of ink height, for a line whose box includes descenders. */
export const FONT_PER_INK_WITH_DESCENDERS = 0.82;

/** The same for a line that reaches no lower than the baseline. */
export const FONT_PER_INK_CAPS_ONLY = 1.05;

// Latin letters that hang below the baseline, plus Turkish/European cedillas
// and ogoneks, and the punctuation that does.
const DESCENDERS = /[gjpqyQçşţęąĢĶĻŅ,;(){}[\]|]/;

export function fontPerInkPx(source: string): number {
  return DESCENDERS.test(source) ? FONT_PER_INK_WITH_DESCENDERS : FONT_PER_INK_CAPS_ONLY;
}
