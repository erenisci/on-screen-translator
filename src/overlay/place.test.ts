import { describe, expect, it } from 'vitest';
import type { Rect } from '../lib/types';
import { around, attachTo, frameAround, hintOn, screenOf, type Attached } from './place';

const screen: Rect = { x: 0, y: 0, w: 1920, h: 1080 };
const second: Rect = { x: 1920, y: 200, w: 1280, h: 720 };
const note = { w: 300, h: 60 };
const attach = (box: Rect, size = note, on = screen) => {
  const frame = frameAround(box, on);
  return attachTo(frame, frame, size, on);
};
const isInside = (place: Attached | Rect, on: Rect) =>
  place.x >= on.x &&
  place.y >= on.y &&
  place.x + place.w <= on.x + on.w &&
  place.y + place.h <= on.y + on.h;

describe('frameAround', () => {
  it('lies around the box and not over what is in it', () => {
    expect(frameAround({ x: 100, y: 100, w: 50, h: 20 }, screen)).toEqual({
      x: 95,
      y: 95,
      w: 60,
      h: 30,
    });
  });

  it('moves inwards at the edge of the desktop', () => {
    expect(frameAround(screen, screen)).toEqual(screen);
  });
});

describe('screenOf', () => {
  it('is the screen with most of the box', () => {
    expect(screenOf({ x: 1900, y: 300, w: 300, h: 100 }, [screen, second])).toBe(second);
    expect(screenOf({ x: 1700, y: 300, w: 300, h: 100 }, [screen, second])).toBe(screen);
  });
});

describe('a note or bar on the box', () => {
  it('hangs under it, flush with the frame', () => {
    const place = attach({ x: 200, y: 200, w: 400, h: 100 });
    expect(place).toMatchObject({ x: 195, y: 305, side: 'below' });
  });

  it('stands above a box at the lower edge, where subtitles are', () => {
    const place = attach({ x: 200, y: 1000, w: 400, h: 70 });
    expect(place.side).toBe('above');
    expect(place.y + place.h).toBe(995);
    expect(isInside(place, screen)).toBe(true);
  });

  it('goes into the box when there is room neither below nor above', () => {
    const place = attach({ x: 0, y: 0, w: 1920, h: 1080 });
    expect(place.side).toBe('inside');
    expect(isInside(place, screen)).toBe(true);
  });

  it('is flush with the right edge of the box when it is too long for the screen', () => {
    const place = attach({ x: 1750, y: 200, w: 100, h: 40 });
    expect(place.x + place.w).toBe(1855);
  });

  it('stays clear of a translation that grew beyond the box', () => {
    const frame = frameAround({ x: 200, y: 200, w: 300, h: 30 }, screen);
    const grown = around([frame, { x: 200, y: 205, w: 300, h: 90 }]);
    expect(attachTo(frame, grown, note, screen).y).toBe(295);
  });

  it('is completely on the screen of the box, wherever the box is', () => {
    for (const on of [screen, second]) {
      for (let x = on.x - 50; x < on.x + on.w; x += 97) {
        for (let y = on.y - 50; y < on.y + on.h; y += 61) {
          for (const [w, h] of [
            [9, 9],
            [700, 40],
            [1400, 900],
          ] as const) {
            const box = { x, y, w, h };
            expect(isInside(attach(box, note, on), on), JSON.stringify(box)).toBe(true);
          }
        }
      }
    }
  });
});

describe('the hint of a screen', () => {
  const size = { w: 500, h: 38 };

  it('is centred near the lower edge, on each screen', () => {
    expect(hintOn(screen, size, [])).toEqual({ ...size, x: 710, y: 1022 });
    expect(hintOn(second, size, [])).toEqual({ ...size, x: 2310, y: 862 });
  });

  it('moves up when the box or its bar would touch it', () => {
    expect(hintOn(screen, size, [{ x: 700, y: 1000, w: 300, h: 60 }]).y).toBe(20);
    expect(hintOn(screen, size, [{ x: 0, y: 1000, w: 300, h: 60 }]).y).toBe(1022);
  });

  it('takes the edge where it covers less when both are taken', () => {
    const bar = { x: 600, y: 1030, w: 400, h: 40 };
    expect(hintOn(screen, size, [screen, bar]).y).toBe(20);
    expect(hintOn(screen, size, [screen]).y).toBe(1022);
  });
});
