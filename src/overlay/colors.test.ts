import { describe, expect, it } from 'vitest';
import { boxColors, contrast, type Rgb } from './colors';

const BLACK = 'rgb(0 0 0)';
const WHITE = 'rgb(255 255 255)';
const textOn = (background: Rgb): Rgb =>
  boxColors(background).text === BLACK ? [0, 0, 0] : [255, 255, 255];

describe('boxColors', () => {
  it('keeps the source background and puts black text on a light one', () => {
    expect(boxColors([250, 250, 250])).toEqual({ background: 'rgb(250 250 250)', text: BLACK });
  });

  it('puts white text on a dark one', () => {
    expect(boxColors([32, 32, 36]).text).toBe(WHITE);
  });

  it('decides by contrast, not by brightness', () => {
    // Bright green and mid grey: the old limit of 140 put white text on both.
    expect(boxColors([0, 200, 0]).text).toBe(BLACK);
    expect(boxColors([128, 128, 128]).text).toBe(BLACK);
    expect(boxColors([0, 0, 255]).text).toBe(WHITE);
  });

  it('can be read on every possible ground', () => {
    let worst = 21;
    for (let r = 0; r <= 255; r += 5) {
      for (let g = 0; g <= 255; g += 5) {
        for (let b = 0; b <= 255; b += 5) {
          worst = Math.min(worst, contrast([r, g, b], textOn([r, g, b])));
        }
      }
    }
    expect(worst).toBeGreaterThanOrEqual(4.5);
  });

  it('falls back to ink with white text when nothing was sampled', () => {
    expect(boxColors(null)).toEqual({ background: 'var(--over)', text: WHITE });
  });

  it('never uses a translucent background', () => {
    for (const bg of [null, [0, 0, 0], [128, 128, 128], [255, 255, 255]] as const) {
      expect(boxColors(bg).background).not.toMatch(/\//);
    }
  });
});

describe('contrast', () => {
  it('spans 1 to 21, in either order', () => {
    expect(contrast([0, 0, 0], [255, 255, 255])).toBeCloseTo(21);
    expect(contrast([255, 255, 255], [0, 0, 0])).toBeCloseTo(21);
    expect(contrast([90, 90, 90], [90, 90, 90])).toBe(1);
  });
});
