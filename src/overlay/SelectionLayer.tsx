import { useRef, type PointerEvent } from 'react';
import { rectFromCorners } from '../lib/coords';
import type { Point, Rect } from '../lib/types';

interface SelectionLayerProps {
  enabled: boolean;
  /** Whether a rect is a box at all. Smaller ones are a slip (FR-25). */
  isBox: (rect_css: Rect) => boolean;
  /** The box while it is being drawn, `null` when there is none (any more). */
  onDraw: (rect_css: Rect | null) => void;
  /** Called on pointer-up with a box that is large enough. */
  onSelected: (rect_css: Rect) => void;
}

/**
 * The drag surface. Draws nothing itself, and reports a box only once it is
 * one: a single click on a finished result changes nothing, and the old result
 * goes when a new box is really being drawn.
 *
 * Works entirely in CSS pixels. Conversion to physical pixels happens in the
 * parent via src/lib/coords.ts — this component never touches a scale factor
 * (invariant 1).
 */
export function SelectionLayer({ enabled, isBox, onDraw, onSelected }: SelectionLayerProps) {
  const anchor_css = useRef<Point | null>(null);

  const boxTo = (event: PointerEvent): Rect | null => {
    if (!anchor_css.current) return null;
    const rect_css = rectFromCorners(anchor_css.current, { x: event.clientX, y: event.clientY });
    return isBox(rect_css) ? rect_css : null;
  };

  return (
    <div
      className="absolute inset-0 cursor-crosshair"
      onPointerDown={(event) => {
        if (!enabled || event.button !== 0) return;
        // Capture so a drag that leaves the window still delivers pointerup.
        event.currentTarget.setPointerCapture(event.pointerId);
        anchor_css.current = { x: event.clientX, y: event.clientY };
      }}
      onPointerMove={(event) => {
        if (anchor_css.current) onDraw(boxTo(event));
      }}
      onPointerUp={(event) => {
        if (!anchor_css.current || event.button !== 0) return;
        const box_css = boxTo(event);
        anchor_css.current = null;
        onDraw(null);
        if (box_css) onSelected(box_css);
      }}
      onPointerCancel={() => {
        anchor_css.current = null;
        onDraw(null);
      }}
    />
  );
}
