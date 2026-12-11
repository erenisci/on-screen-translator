import { describe, expect, it } from 'vitest';
import { FONT_PER_INK_CAPS_ONLY, FONT_PER_INK_WITH_DESCENDERS, fontPerInkPx } from './inkHeight';

describe('fontPerInkPx', () => {
  it('uses the descender factor when the line hangs below the baseline', () => {
    expect(fontPerInkPx('Press E to open your inventory.')).toBe(FONT_PER_INK_WITH_DESCENDERS);
    expect(fontPerInkPx('Açmak için E tuşuna bas')).toBe(FONT_PER_INK_WITH_DESCENDERS);
  });

  it('scales up a line whose ink stops at the baseline', () => {
    expect(fontPerInkPx('Error code: 0x80072EE7')).toBe(FONT_PER_INK_CAPS_ONLY);
    expect(fontPerInkPx('Week 10')).toBe(FONT_PER_INK_CAPS_ONLY);
  });

  it('never shrinks a caps-only line below the descender case', () => {
    expect(FONT_PER_INK_CAPS_ONLY).toBeGreaterThan(FONT_PER_INK_WITH_DESCENDERS);
  });
});
