import type { Rect } from '../lib/types';
import { FRAME_PX } from './place';
import { LINE_HEIGHT, PAD_X, PAD_Y, type PlacedLine } from './placeLines';

/** The same family that fitText measures with, or every measurement is a confident lie. */
export const RESULT_FONT = "'Segoe UI Variable Text', 'Segoe UI', sans-serif";

/**
 * The headline feature (F7): translated text drawn over the original blocks.
 * Where each one stands and how large its letters are is decided in
 * placeLines.ts; this only draws.
 */
export function ResultLayer({
  placed,
  frame_css,
}: {
  placed: readonly PlacedLine[];
  frame_css: Rect;
}) {
  return (
    <>
      {/* Three layers over all blocks: what hides the originals, then the
          grounds of the translations, then the letters. So no original shows,
          and no letter stands on the colour of another block. */}
      {placed.map(({ colors, cover_css }, index) => (
        <Ground key={index} rect_css={cover_css} color={colors.background} />
      ))}
      {placed.map(({ colors, rect_css }, index) => (
        <Ground
          key={index}
          rect_css={rect_css}
          color={colors.background}
          above={reachesOut(rect_css, frame_css)}
        />
      ))}
      {placed.map(({ line, fit, colors, rect_css, textTop_css }, index) => (
        <div
          key={index}
          // Only a clipped one takes the mouse, to show the whole text when
          // pointed at. Over all others the next box can begin.
          className={
            'absolute font-medium ' +
            (fit.clipped ? 'pointer-events-auto ' : 'pointer-events-none ') +
            (reachesOut(rect_css, frame_css) ? 'z-20' : 'z-0')
          }
          style={{
            left: rect_css.x + PAD_X,
            top: textTop_css,
            width: rect_css.w - PAD_X * 2,
            color: colors.text,
            fontSize: fit.fontPx,
            lineHeight: LINE_HEIGHT,
            fontFamily: RESULT_FONT,
          }}
          title={fit.clipped ? line.translated : undefined}
        >
          {fit.lines.map((text, lineIndex) => (
            <div key={lineIndex} className="whitespace-pre">
              {text}
            </div>
          ))}
        </div>
      ))}
    </>
  );
}

function Ground({
  rect_css,
  color,
  above = false,
}: {
  rect_css: Rect;
  color: string;
  /** The frame must not cross out a translation that grew beyond it. */
  above?: boolean;
}) {
  return (
    <div
      className={`pointer-events-none absolute rounded-mark ${above ? 'z-20' : 'z-0'}`}
      style={{
        left: rect_css.x,
        top: rect_css.y,
        width: rect_css.w,
        height: rect_css.h,
        backgroundColor: color,
      }}
    />
  );
}

/** Letters under the frame count as outside: it would cross them out. */
function reachesOut(block: Rect, frame: Rect): boolean {
  return (
    block.y < frame.y - PAD_Y ||
    block.x + block.w - PAD_X > frame.x + frame.w - FRAME_PX ||
    block.y + block.h - PAD_Y > frame.y + frame.h - FRAME_PX
  );
}
