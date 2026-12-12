import { useMemo } from 'react';
import { physicalToCssLength, physicalToCssRect, type OverlayView } from '../lib/coords';
import { boxColors } from './colors';
import { createCanvasMeasurer, DEFAULT_MIN_FONT_PX, fitText } from './fitText';
import { fontPerInkPx } from './inkHeight';
import type { TranslatedLine } from '../lib/types';

interface ResultLayerProps {
  lines: TranslatedLine[];
  view: OverlayView;
  /** The user's text size, percent (Settings). 100 = the source's own size. */
  textScale?: number;
}

const LINE_HEIGHT = 1.2;

/**
 * The box grows outward by this much on each side (matches `px-1`), so the
 * text area is exactly the source width that fitText measured against, and
 * the backdrop also hides the anti-aliased edge of the original glyphs.
 */
const PAD_X = 4;
const PAD_Y = 2;
const FONT_FAMILY = "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif";

/** Confidence below this gets a visible hint — a wrong translation must not look authoritative. */
const LOW_CONFIDENCE = 0.6;

/**
 * `null` means the engine reports no confidence at all (TD-09), which is the
 * normal case for the Windows engine. Unknown is NOT low: flagging every line
 * on every capture would train the user to ignore the marker, which is exactly
 * what makes it useless on the day it means something.
 */
const isLowConfidence = (confidence: number | null): boolean =>
  confidence !== null && confidence < LOW_CONFIDENCE;

/**
 * The headline feature (F7): translated text drawn over the original blocks.
 *
 * Every box is positioned from the OCR bbox, converted once through
 * src/lib/coords.ts, and fitted through the shrink -> wrap -> clip ladder.
 * Boxes that would collide after growing are nudged down so growth never makes
 * two translations unreadable.
 */
export function ResultLayer({ lines, view, textScale = 100 }: ResultLayerProps) {
  const measure = useMemo(() => createCanvasMeasurer(FONT_FAMILY), []);

  const placed = useMemo(() => {
    // Top-to-bottom, so a box can only ever be pushed past boxes already placed.
    const ordered = [...lines].sort((a, b) => a.bbox.y - b.bbox.y);

    let occupiedUntil = Number.NEGATIVE_INFINITY;
    const scale = Math.max(1, textScale / 100);

    return ordered.map((line) => {
      const box_css = physicalToCssRect(line.bbox, view);
      const lineHeight_css = physicalToCssLength(line.lineHeight, view);

      // A source line's own height is the most honest starting font size —
      // the LINE's, not the block's: a three-line paragraph's box is three
      // lines tall, and sizing from it would draw the translation in 3x type.
      // The OCR height is ink height, which depends on whether the line has
      // descenders — see inkHeight.ts.
      //
      // A larger text size (Settings) scales that starting size, and stops the
      // shrink step from undoing it: the translation may then wrap onto more
      // lines and take up to half the extra width, but stays at least 80% of
      // the size asked for.
      const sourceFontPx = Math.floor(lineHeight_css * fontPerInkPx(line.source));
      const maxFontPx = Math.max(DEFAULT_MIN_FONT_PX, Math.floor(sourceFontPx * scale));
      const minFontPx =
        scale > 1
          ? Math.max(DEFAULT_MIN_FONT_PX, Math.floor(maxFontPx * 0.8))
          : DEFAULT_MIN_FONT_PX;
      const width_css = box_css.w * (1 + (scale - 1) / 2);

      const fit = fitText(line.translated, {
        boxWidth: width_css,
        // The OCR box is ink-tall, not line-tall: a one-line box is shorter
        // than one line of text at the size it was written in. Without this
        // floor, the shrink step sizes every single line down to fit its own
        // ink and "Error code: 0x80072EE7" comes out at 60% of the original.
        boxHeight: Math.max(box_css.h, maxFontPx * LINE_HEIGHT),
        // Growth is allowed to three source lines beyond the block. Past that a
        // single translation would swallow the layout it is annotating.
        maxGrowHeight: box_css.h + lineHeight_css * 3 * scale,
        maxFontPx,
        minFontPx,
        lineHeight: LINE_HEIGHT,
        measure,
      });

      // Never shorter than the source block: a translation that fits in fewer
      // lines than the original must still hide all of it, or the reader gets
      // the tail of the original peeking out under the translation.
      const height = Math.max(fit.height, box_css.h);
      const top = Math.max(box_css.y, occupiedUntil);
      occupiedUntil = top + height;

      return { line, box_css, width_css, fit, top, height, colors: boxColors(line.background) };
    });
  }, [lines, view, measure, textScale]);

  return (
    <div className="pointer-events-none absolute inset-0">
      {placed.map(({ line, box_css, width_css, fit, top, height, colors }, index) => (
        <div
          key={`${line.bbox.x},${line.bbox.y},${index}`}
          // pointer-events-auto only here, so hovering a clipped translation can
          // reveal the full text without the layer swallowing the next drag.
          className="pointer-events-auto absolute overflow-hidden rounded-sm px-1"
          style={{
            left: box_css.x - PAD_X,
            top: top - PAD_Y,
            width: width_css + PAD_X * 2,
            height: height + PAD_Y * 2,
            backgroundColor: colors.background,
            color: colors.text,
            boxShadow: `0 0 0 1px ${colors.ring}`,
            fontSize: fit.fontPx,
            lineHeight: LINE_HEIGHT,
            fontFamily: FONT_FAMILY,
            fontWeight: 500,
          }}
          title={fit.clipped || isLowConfidence(line.confidence) ? line.translated : undefined}
        >
          {fit.lines.map((text, lineIndex) => (
            <div key={lineIndex} className="whitespace-pre">
              {text}
            </div>
          ))}
          {isLowConfidence(line.confidence) ? (
            <span
              className="absolute right-0 top-0 h-1.5 w-1.5 rounded-full bg-amber-500"
              aria-label="low confidence"
            />
          ) : null}
        </div>
      ))}
    </div>
  );
}
