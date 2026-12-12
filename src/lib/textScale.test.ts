import { describe, expect, it } from 'vitest';
import { stepTextScale, TEXT_SCALES } from './textScale';

describe('stepTextScale', () => {
  it('moves one step along the list', () => {
    expect(stepTextScale(100, 1)).toBe(125);
    expect(stepTextScale(150, -1)).toBe(125);
  });

  it('stops at both ends', () => {
    expect(stepTextScale(100, -1)).toBe(100);
    expect(stepTextScale(200, 1)).toBe(200);
  });

  it('lands on the list from a value that is not on it', () => {
    expect(stepTextScale(130, 1)).toBe(150);
    expect(stepTextScale(130, -1)).toBe(125);
    expect(TEXT_SCALES).toContain(stepTextScale(999, -1));
  });
});
