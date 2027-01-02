/**
 * Colours for a translation drawn over its source: the source's own
 * background, opaque, and black or white text, whichever can be read better on
 * it. Text and ground always come from the same value, so even a wrongly
 * guessed ground is only a patch of another colour and still readable
 * (docs/design.md, Translated block).
 */

export type Rgb = readonly [number, number, number];

export interface BoxColors {
  background: string;
  text: string;
}

const BLACK = 'rgb(0 0 0)';
const WHITE = 'rgb(255 255 255)';

/** Relative luminance, 0 to 1 (WCAG 2). */
export function luminance(color: Rgb): number {
  const [r, g, b] = color.map((channel) => {
    const c = channel / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** Contrast of two colours, 1 to 21 (WCAG 2). */
export function contrast(a: Rgb, b: Rgb): number {
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (light + 0.05) / (dark + 0.05);
}

export function boxColors(background: Rgb | null): BoxColors {
  // Nothing could be sampled: the ink of our own bar.
  if (!background) return { background: 'var(--over)', text: WHITE };
  const [r, g, b] = background;
  return {
    // Fully opaque: any transparency lets the original glyphs show through,
    // and they are high-contrast against exactly this colour.
    background: `rgb(${r} ${g} ${b})`,
    text: contrast(background, [0, 0, 0]) >= contrast(background, [255, 255, 255]) ? BLACK : WHITE,
  };
}
