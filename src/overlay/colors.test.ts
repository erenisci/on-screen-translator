import { describe, expect, it } from 'vitest';
import { boxColors, luma } from './colors';

describe('boxColors', () => {
  it('keeps the source background and puts dark text on a light one', () => {
    const colors = boxColors([250, 250, 250]);
    expect(colors.background).toBe('rgb(250 250 250)');
    expect(colors.text).toBe('rgb(17 17 17)');
  });

  it('puts light text on a dark one', () => {
    expect(boxColors([32, 32, 36]).text).toBe('rgb(245 245 245)');
  });

  it('treats saturated mid-tones by brightness, not by channel', () => {
    // Pure yellow is bright; pure blue is dark.
    expect(boxColors([255, 255, 0]).text).toBe('rgb(17 17 17)');
    expect(boxColors([0, 0, 255]).text).toBe('rgb(245 245 245)');
  });

  it('falls back to white when the background is unknown', () => {
    expect(boxColors(null).background).toBe('rgb(255 255 255)');
  });

  it('never uses a translucent background', () => {
    for (const bg of [null, [0, 0, 0], [128, 128, 128], [255, 255, 255]] as const) {
      expect(boxColors(bg).background).not.toMatch(/\//);
    }
  });
});

describe('luma', () => {
  it('spans 0 to 255', () => {
    expect(luma([0, 0, 0])).toBe(0);
    expect(luma([255, 255, 255])).toBe(255);
  });
});
