/**
 * Where the things around the box stand: its frame, the bar or note that hangs
 * on it, and the hint of each screen. Pure, and all in CSS pixels of the
 * overlay; the conversion happened before, in coords.ts (invariant 1).
 *
 * One rule carries everything: what has to be read is always completely on one
 * screen. In 1.0.2 a message under a box at the lower edge, where subtitles
 * are, could not be read.
 */
import { clampRectToBounds } from '../lib/coords';
import type { Rect } from '../lib/types';

export interface Size {
  w: number;
  h: number;
}

/** Ink, three of yellow, ink. */
export const FRAME_PX = 5;
/** The area read before: ink, yellow, ink. */
export const THIN_FRAME_PX = 3;
/** From the edge of the screen to the hint. */
export const HINT_MARGIN_PX = 20;

const right = (rect: Rect) => rect.x + rect.w;
const bottom = (rect: Rect) => rect.y + rect.h;
const area = (rect: Rect) => rect.w * rect.h;
/** A value kept between two limits; the lower one wins if they cross. */
const within = (value: number, low: number, high: number) => Math.max(low, Math.min(value, high));

/** The outer edge of a frame around `box`. At the edge of the desktop it moves inwards. */
export function frameAround(box: Rect, desktop: Rect, width: number = FRAME_PX): Rect {
  const outer = {
    x: box.x - width,
    y: box.y - width,
    w: box.w + 2 * width,
    h: box.h + 2 * width,
  };
  return clampRectToBounds(outer, desktop);
}

/** The smallest rect around all of them. */
export function around(rects: readonly [Rect, ...Rect[]]): Rect {
  const x = Math.min(...rects.map((rect) => rect.x));
  const y = Math.min(...rects.map((rect) => rect.y));
  return {
    x,
    y,
    w: Math.max(...rects.map(right)) - x,
    h: Math.max(...rects.map(bottom)) - y,
  };
}

/** The screen a box belongs to: the one that holds most of it. */
export function screenOf(box: Rect, screens: readonly [Rect, ...Rect[]]): Rect {
  return screens.reduce((best, screen) =>
    area(clampRectToBounds(box, screen)) > area(clampRectToBounds(box, best)) ? screen : best,
  );
}

export interface Attached extends Rect {
  side: 'below' | 'above' | 'inside';
}

/**
 * The place of a bar or note of `size`: hanging below, standing above when
 * there is no room, and inside the box at the bottom when there is none either.
 *
 * `covered` is the frame and every translation that grew beyond it: the bar
 * keeps clear of both.
 */
export function attachTo(frame: Rect, covered: Rect, size: Size, screen: Rect): Attached {
  const seen = clampRectToBounds(frame, screen);
  const text = clampRectToBounds(covered, screen);

  // Flush with the left edge of the frame; too long for the screen: with the right one.
  const fits = seen.x + size.w <= right(screen);
  const x = within(fits ? seen.x : right(seen) - size.w, screen.x, right(screen) - size.w);

  if (bottom(text) + size.h <= bottom(screen)) {
    return { ...size, x, y: bottom(text), side: 'below' };
  }
  if (text.y - size.h >= screen.y) {
    return { ...size, x, y: text.y - size.h, side: 'above' };
  }
  const y = within(bottom(seen) - size.h, screen.y, bottom(screen) - size.h);
  return { ...size, x, y, side: 'inside' };
}

/**
 * The hint of a screen: centred near its lower edge, or near the upper one if
 * it would cover the box, its bar or a translation. When both would, the one
 * that covers less.
 */
export function hintOn(screen: Rect, size: Size, avoid: readonly Rect[]): Rect {
  const x = within(screen.x + (screen.w - size.w) / 2, screen.x, right(screen) - size.w);
  const low = { ...size, x, y: bottom(screen) - HINT_MARGIN_PX - size.h };
  const high = { ...size, x, y: screen.y + HINT_MARGIN_PX };
  const covers = (place: Rect) =>
    avoid.reduce((sum, rect) => sum + area(clampRectToBounds(rect, place)), 0);
  return covers(high) < covers(low) ? high : low;
}
