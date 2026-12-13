import { useCallback, useRef, useState } from 'react';
import { rectFromCorners } from '../lib/coords';
import type { Point, Rect } from '../lib/types';
import type { Tone } from './colors';

interface SelectionLayerProps {
  /** Called on pointer-up with the selection in CSS pixels. */
  onSelected: (rect_css: Rect) => void;
  /** Called on the first pointer-down, so the parent can clear a previous result. */
  onSelectionStart: () => void;
  /** A finished selection to keep highlighted while the pipeline runs. */
  frozenSelection_css: Rect | null;
  enabled: boolean;
  /** Light or dark area under a finished selection, once the result is in. */
  tone?: Tone | null;
}

/**
 * The frame around the selection: 2 px, with a hairline of the opposite
 * shade outside it, so it reads on any background. Once the area is known to
 * be dark it turns near-white; on a light area, a deeper blue.
 */
const FRAME: Record<Tone | 'default', { border: string; halo: string }> = {
  default: { border: 'var(--color-selection)', halo: 'rgb(0 0 0 / 0.45)' },
  dark: { border: 'rgb(255 255 255 / 0.92)', halo: 'rgb(0 0 0 / 0.6)' },
  light: { border: '#0284c7', halo: 'rgb(255 255 255 / 0.7)' },
};

/** Big enough to cover any virtual desktop; the scrim is drawn as an outset shadow. */
const SCRIM_SPREAD_PX = 99999;

/**
 * The drag surface: selection rectangle with a light scrim outside it, live size
 * readout. Before the first drag nothing is dimmed.
 *
 * Works entirely in CSS pixels. Conversion to physical pixels happens in the
 * parent via src/lib/coords.ts — this component never touches a scale factor
 * (invariant 1).
 */
export function SelectionLayer({
  onSelected,
  onSelectionStart,
  frozenSelection_css,
  enabled,
  tone = null,
}: SelectionLayerProps) {
  const [anchor_css, setAnchor] = useState<Point | null>(null);
  const [cursor_css, setCursor] = useState<Point | null>(null);
  const surfaceRef = useRef<HTMLDivElement>(null);

  const dragging_css = anchor_css && cursor_css ? rectFromCorners(anchor_css, cursor_css) : null;
  const shown_css = dragging_css ?? frozenSelection_css;
  const frame = FRAME[dragging_css ? 'default' : (tone ?? 'default')];

  const handlePointerDown = useCallback(
    (event: React.PointerEvent<HTMLDivElement>) => {
      if (!enabled || event.button !== 0) return;
      // Capture so a drag that leaves the window still delivers pointerup.
      event.currentTarget.setPointerCapture(event.pointerId);
      const point = { x: event.clientX, y: event.clientY };
      setAnchor(point);
      setCursor(point);
      onSelectionStart();
    },
    [enabled, onSelectionStart],
  );

  const handlePointerMove = useCallback(
    (event: React.PointerEvent<HTMLDivElement>) => {
      if (!anchor_css) return;
      setCursor({ x: event.clientX, y: event.clientY });
    },
    [anchor_css],
  );

  const handlePointerUp = useCallback(
    (event: React.PointerEvent<HTMLDivElement>) => {
      if (!anchor_css) return;
      const rect_css = rectFromCorners(anchor_css, { x: event.clientX, y: event.clientY });
      setAnchor(null);
      setCursor(null);
      onSelected(rect_css);
    },
    [anchor_css, onSelected],
  );

  return (
    <div
      ref={surfaceRef}
      className="absolute inset-0 cursor-crosshair"
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
      onPointerUp={handlePointerUp}
      onPointerCancel={handlePointerUp}
    >
      {shown_css ? (
        <div
          className="absolute border-2"
          style={{
            borderColor: frame.border,
            left: shown_css.x,
            top: shown_css.y,
            width: shown_css.w,
            height: shown_css.h,
            boxShadow: `0 0 0 1px ${frame.halo}, 0 0 0 ${SCRIM_SPREAD_PX}px var(--color-scrim)`,
          }}
        />
      ) : (
        // Nothing selected yet: the frozen screen is shown exactly as it was.
        // Dimming all of it read as "the screen went pale"; a thin frame and
        // the hint say "selecting" without changing a single pixel inside.
        <div className="pointer-events-none absolute inset-0 shadow-[inset_0_0_0_2px_var(--color-selection)]" />
      )}

      {dragging_css ? <SizeReadout rect_css={dragging_css} /> : null}
    </div>
  );
}

const READOUT_OFFSET = 8;
const READOUT_WIDTH = 92;
const READOUT_HEIGHT = 24;

/** FR-23: live size in CSS pixels, flipped so it never runs off the screen edge. */
function SizeReadout({ rect_css }: { rect_css: Rect }) {
  const wantsBelow = rect_css.y < READOUT_HEIGHT + READOUT_OFFSET;
  const top = wantsBelow
    ? rect_css.y + rect_css.h + READOUT_OFFSET
    : rect_css.y - READOUT_HEIGHT - READOUT_OFFSET;

  const overflowsRight = rect_css.x + READOUT_WIDTH > window.innerWidth;
  const left = overflowsRight ? window.innerWidth - READOUT_WIDTH - READOUT_OFFSET : rect_css.x;

  return (
    <div
      className="pointer-events-none absolute rounded bg-black/75 px-2 py-1 text-center font-mono text-xs tabular-nums text-white"
      style={{ left, top, width: READOUT_WIDTH }}
    >
      {Math.round(rect_css.w)} × {Math.round(rect_css.h)}
    </div>
  );
}
