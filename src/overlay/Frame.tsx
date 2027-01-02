import type { Rect } from '../lib/types';

/**
 * Yellow between two lines of ink, so that one of them is seen on any ground.
 * Nothing outside the frame is dimmed, in no state.
 */
const LINES = {
  box: 'inset 0 0 0 1px var(--over), inset 0 0 0 4px var(--mark), inset 0 0 0 5px var(--over)',
  /** The area that was read before. */
  before: 'inset 0 0 0 1px var(--over), inset 0 0 0 2px var(--mark), inset 0 0 0 3px var(--over)',
  /** The edge of a screen while nothing is drawn yet. */
  screen: 'inset 0 0 0 3px var(--mark), inset 0 0 0 4px var(--over)',
} as const;

export function Frame({ rect_css, lines }: { rect_css: Rect; lines: keyof typeof LINES }) {
  return (
    <div
      className="pointer-events-none absolute z-10"
      style={{
        left: rect_css.x,
        top: rect_css.y,
        width: rect_css.w,
        height: rect_css.h,
        boxShadow: LINES[lines],
      }}
    />
  );
}
