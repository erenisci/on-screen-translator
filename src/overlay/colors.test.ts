import { describe, expect, it } from 'vitest';
import { boxColors, luma, selectionTone } from './colors';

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

describe('selectionTone', () => {
  it('calls a dark-mode screen dark and a document light', () => {
    expect(
      selectionTone([
        [30, 30, 30],
        [40, 40, 44],
      ]),
    ).toBe('dark');
    expect(selectionTone([[250, 250, 250]])).toBe('light');
  });

  it('ignores lines with no sampled background, and gives up with none', () => {
    expect(selectionTone([null, [20, 20, 20]])).toBe('dark');
    expect(selectionTone([null])).toBeNull();
    expect(selectionTone([])).toBeNull();
  });
});

describe('the box edge', () => {
  it('is clearly visible on both light and dark backgrounds', () => {
    expect(boxColors([20, 20, 20]).ring).toBe('rgb(255 255 255 / 0.55)');
    expect(boxColors([250, 250, 250]).ring).toBe('rgb(0 0 0 / 0.35)');
  });
});
