/**
 * Colours for a translation drawn over its source: the source's own
 * background, opaque, with whichever of near-black or near-white text reads
 * better on it. The result looks like part of the app it covers rather than a
 * sticker on top of it.
 */

export interface BoxColors {
  background: string;
  text: string;
  /** A hairline that separates the box from an identical background. */
  ring: string;
}

const FALLBACK: BoxColors = {
  background: 'rgb(255 255 255)',
  text: 'rgb(17 17 17)',
  ring: 'rgb(0 0 0 / 0.12)',
};

/** Rec. 601 luma, 0-255 — the same formula the core samples with. */
export function luma([r, g, b]: readonly [number, number, number]): number {
  return (r * 299 + g * 587 + b * 114) / 1000;
}

export function boxColors(background: readonly [number, number, number] | null): BoxColors {
  if (!background) return FALLBACK;
  const [r, g, b] = background;
  const light = luma(background) >= 140;
  return {
    // Fully opaque: any transparency lets the original glyphs show through,
    // and they are high-contrast against exactly this colour.
    background: `rgb(${r} ${g} ${b})`,
    text: light ? 'rgb(17 17 17)' : 'rgb(245 245 245)',
    ring: light ? 'rgb(0 0 0 / 0.12)' : 'rgb(255 255 255 / 0.16)',
  };
}
