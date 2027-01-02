/**
 * OCR line boxes are measured from ink, not from the font's line box. A line
 * with descenders ("Press E to open your inventory") spans ascender to
 * descender; a line without ("Error code: 0x80072EE7") spans only the cap
 * height, about 30% less. Sizing both with one factor draws the second in
 * visibly smaller type.
 */

/**
 * Font px per px of ink height, for a line whose box includes descenders.
 *
 * Measured on Segoe UI, which draws the translation: its ink is 0.97 of the
 * font size from ascender to descender and 0.75 without descenders. Equal ink
 * is equal size to the eye, whatever font the original has.
 */
export const FONT_PER_INK_WITH_DESCENDERS = 1.03;

/** The same for a line that reaches no lower than the baseline. */
export const FONT_PER_INK_CAPS_ONLY = 1.33;

/**
 * From the top of a line box (line height 1.2) down to the ink of a tall
 * letter, in parts of the font size. The line starts this much above the
 * ink of the original, so that letters stand on letters.
 */
export const INK_BELOW_LINE_TOP = 0.26;

/** From the top of a line box down to the lowest ink, a little beyond the box. */
export const INK_BOTTOM = 1.23;

// Latin letters that hang below the baseline, plus Turkish/European cedillas
// and ogoneks, and the punctuation that does.
const DESCENDERS = /[gjpqyQçşţęąĢĶĻŅ,;(){}[\]|]/;

export function fontPerInkPx(source: string): number {
  return DESCENDERS.test(source) ? FONT_PER_INK_WITH_DESCENDERS : FONT_PER_INK_CAPS_ONLY;
}
