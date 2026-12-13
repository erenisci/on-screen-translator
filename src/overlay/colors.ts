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
  ring: 'rgb(0 0 0 / 0.35)',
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
    // Strong enough to see where the box ends on a background of its own
    // colour — a faint hairline vanished on dark screens.
    ring: light ? 'rgb(0 0 0 / 0.35)' : 'rgb(255 255 255 / 0.55)',
  };
}

export type Tone = 'light' | 'dark';

/**
 * Whether the selected area is light or dark, from the backgrounds the core
 * sampled behind its lines. The selection frame switches colour on it so it
 * stays visible on a dark screen. `null` when nothing was sampled.
 */
export function selectionTone(
  backgrounds: readonly (readonly [number, number, number] | null)[],
): Tone | null {
  const sampled = backgrounds.filter((b): b is readonly [number, number, number] => b !== null);
  if (sampled.length === 0) return null;
  const average = sampled.reduce((sum, b) => sum + luma(b), 0) / sampled.length;
  return average >= 140 ? 'light' : 'dark';
}
