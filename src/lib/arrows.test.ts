import { describe, expect, it } from 'vitest';
import { arrowTarget } from './arrows';

describe('arrowTarget', () => {
  it('goes to the neighbour and round at the ends', () => {
    expect(arrowTarget('ArrowDown', 0, 3)).toBe(1);
    expect(arrowTarget('ArrowRight', 2, 3)).toBe(0);
    expect(arrowTarget('ArrowUp', 0, 3)).toBe(2);
    expect(arrowTarget('ArrowLeft', 2, 3)).toBe(1);
  });

  it('jumps with Home and End', () => {
    expect(arrowTarget('Home', 2, 3)).toBe(0);
    expect(arrowTarget('End', 0, 3)).toBe(2);
  });

  it('leaves every other key alone', () => {
    expect(arrowTarget('Tab', 1, 3)).toBeNull();
    expect(arrowTarget('Enter', 1, 3)).toBeNull();
    expect(arrowTarget('ArrowDown', 0, 0)).toBeNull();
  });
});
