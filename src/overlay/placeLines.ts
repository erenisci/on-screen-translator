import { physicalToCssLength, physicalToCssRect, type OverlayView } from '../lib/coords';
import type { Rect, TranslatedLine } from '../lib/types';
import { boxColors, type BoxColors } from './colors';
import { DEFAULT_MIN_FONT_PX, fitText, type FitResult, type MeasureText } from './fitText';
import { fontPerInkPx, INK_BELOW_LINE_TOP, INK_BOTTOM } from './inkHeight';

export const LINE_HEIGHT = 1.2;

/**
 * The ground reaches beyond the letters by this much on each side, so that it
 * also hides the anti-aliased edge of the original glyphs.
 */
export const PAD_X = 4;
export const PAD_Y = 2;

/** How far the line box reaches above its letters. */
const above = (fontPx: number): number => Math.round(fontPx * INK_BELOW_LINE_TOP);

/** How far letters may reach over the edge of their ground. */
const TAIL = 5;

/** One pixel at least, for the soft edges of the original. */
const padding = (room_physical: number, view: OverlayView): number =>
  Math.min(PAD_Y, Math.max(1, physicalToCssLength(room_physical, view)));

/** Room between a translation and the next original in the same row. */
const COLUMN_GAP = 12;

export interface PlacedLine {
  line: TranslatedLine;
  fit: FitResult;
  colors: BoxColors;
  /** The ground: around the letters, with the padding. */
  rect_css: Rect;
  /** Top of the first line box, which begins above its letters. */
  textTop_css: number;
  /** Where its letters end, tails included. */
  inkBottom_css: number;
  /** The original with the padding, to be hidden wherever the translation went. */
  cover_css: Rect;
}

interface Source {
  line: TranslatedLine;
  box_css: Rect;
  lineHeight_css: number;
  /** Font size of the original, as far as its ink tells. */
  fontPx: number;
}

/**
 * Every block is positioned from the OCR bbox, converted once through
 * src/lib/coords.ts, and fitted through the shrink -> wrap -> clip ladder.
 * A block that would cover one above it is nudged down. Only one that stands
 * over it: texts beside each other, as in a table, have nothing to do with one
 * another.
 */
export function placeLines(
  lines: readonly TranslatedLine[],
  view: OverlayView,
  textScale: number,
  measure: MeasureText,
): PlacedLine[] {
  const scale = Math.max(1, textScale / 100);
  const sources = lines
    .map((line): Source => {
      const lineHeight_css = physicalToCssLength(line.lineHeight, view);
      return {
        line,
        box_css: physicalToCssRect(line.bbox, view),
        lineHeight_css,
        // A source line's own height is the most honest starting font size —
        // the LINE's, not the block's: a three-line paragraph's box is three
        // lines tall, and sizing from it would draw the translation in 3x
        // type. The OCR height is ink height, which depends on whether the
        // line has descenders — see inkHeight.ts.
        fontPx: lineHeight_css * fontPerInkPx(line.source),
      };
    })
    // Top-to-bottom, so a box can only ever be pushed past boxes already placed.
    .sort((a, b) => a.box_css.y - b.box_css.y || a.box_css.x - b.box_css.x);

  const placed: PlacedLine[] = [];

  for (const source of sources) {
    const { line, lineHeight_css } = source;
    const box_css = alignedLeft(source, sources);
    const sourceFontPx = Math.floor(evenFontPx(source, sources));

    // A larger text size (Settings) scales that starting size, and stops the
    // shrink step from undoing it: the translation may then wrap onto more
    // lines and take up to half the extra width, but stays at least 80% of
    // the size asked for.
    const maxFontPx = Math.max(DEFAULT_MIN_FONT_PX, Math.floor(sourceFontPx * scale));
    const minFontPx =
      scale > 1 ? Math.max(DEFAULT_MIN_FONT_PX, Math.floor(maxFontPx * 0.8)) : DEFAULT_MIN_FONT_PX;

    const fitInto = (boxWidth: number) =>
      fitText(line.translated, {
        boxWidth,
        // The OCR box is ink-tall, not line-tall: a one-line box is shorter
        // than one line of text at the size it was written in. Without this
        // floor, the shrink step sizes every single line down to fit its own
        // ink and "Error code: 0x80072EE7" comes out at 60% of the original.
        boxHeight: Math.max(box_css.h + above(sourceFontPx), maxFontPx * LINE_HEIGHT),
        // Growth is allowed to three source lines beyond the block. Past that a
        // single translation would swallow the layout it is annotating.
        maxGrowHeight: box_css.h + lineHeight_css * 3 * scale,
        maxFontPx,
        minFontPx,
        lineHeight: LINE_HEIGHT,
        measure,
      });

    // As wide as the original if that is enough. If not, the empty ground at
    // its right comes before smaller letters.
    let width_css = box_css.w;
    let fit = fitInto(width_css);
    if (fit.fontPx < maxFontPx || fit.grew || fit.clipped) {
      const wider = Math.max(
        box_css.w + physicalToCssLength(line.room.right, view),
        Math.min(box_css.w * (1 + (scale - 1) / 2), widthToNext(box_css, sources)),
      );
      if (wider > width_css) {
        width_css = wider;
        fit = fitInto(width_css);
      }
    }
    const longest = Math.max(0, ...fit.lines.map((text) => measure(text, fit.fontPx)));
    // One pixel more: measured and drawn widths differ by fractions.
    const drawn_css = Math.max(box_css.w, Math.min(width_css, longest) + 1);

    const x = box_css.x - PAD_X;
    const w = drawn_css + PAD_X * 2;
    // Only letters have to keep clear of letters. All grounds are drawn before
    // all texts, so they may overlap: if they pushed each other, a tight table
    // would slide further down with every row.
    let inkTop = box_css.y;
    for (const { rect_css: other, inkBottom_css } of placed) {
      const isOver = other.x + PAD_X < x + w && other.x + other.w - PAD_X > x;
      if (isOver) inkTop = Math.max(inkTop, inkBottom_css + 1);
    }
    const textTop_css = inkTop - above(fit.fontPx);
    const ink_css = ((fit.lines.length - 1) * LINE_HEIGHT + INK_BOTTOM) * fit.fontPx;
    const inkBottom = textTop_css + ink_css;
    const sourceBottom = box_css.y + box_css.h;

    // The ground ends where the bar or cell it stands on ends, or it would
    // bite into the next colour.
    const padTop = padding(line.room.above, view);
    const padBottom = padding(line.room.below, view);
    // Letters of the original that reach out of their box have to be hidden too.
    const inkAbove = physicalToCssLength(line.room.inkAbove, view);
    const inkBelow = physicalToCssLength(line.room.inkBelow, view);
    const top = inkTop - (inkTop === box_css.y ? padTop : PAD_Y);
    // Never shorter than the source block, so that the ground is one piece.
    // Tails may hang over the edge, a further line needs ground of its own.
    const edge = sourceBottom + padBottom;
    const bottom = inkBottom <= edge + TAIL ? edge : inkBottom + PAD_Y;

    placed.push({
      line,
      fit,
      colors: boxColors(line.background),
      rect_css: { x, y: top, w, h: bottom - top },
      textTop_css,
      inkBottom_css: inkBottom,
      cover_css: {
        x,
        y: box_css.y - inkAbove - padTop,
        w: box_css.w + PAD_X * 2,
        h: box_css.h + inkAbove + inkBelow + padTop + padBottom,
      },
    });
  }
  return placed;
}

/**
 * Each line is measured a little differently, and the entries of one menu would
 * come out in five sizes. So the middle one of all that are about as large.
 */
function evenFontPx(source: Source, all: readonly Source[]): number {
  const alike = all
    .map(({ fontPx }) => fontPx)
    .filter((fontPx) => Math.abs(fontPx - source.fontPx) <= source.fontPx * 0.35)
    .sort((a, b) => a - b);
  const middle = alike.length >> 1;
  const upper = alike[middle] ?? source.fontPx;
  const lower = alike[middle - 1] ?? upper;
  return alike.length % 2 === 1 ? upper : (lower + upper) / 2;
}

/** The same for the left edge: blocks within a few pixels get one edge. */
function alignedLeft({ box_css }: Source, all: readonly Source[]): Rect {
  const reach = Math.min(6, box_css.h / 2);
  const x = Math.min(
    ...all.map((other) => other.box_css.x).filter((x) => Math.abs(x - box_css.x) <= reach),
  );
  return { ...box_css, x, w: box_css.w + box_css.x - x };
}

/** How wide a block may become before it reaches the next original in its row. */
function widthToNext(box_css: Rect, all: readonly Source[]): number {
  const edges = all
    .map(({ box_css: other }) => other)
    .filter(
      (other) =>
        other.x >= box_css.x + box_css.w &&
        other.y < box_css.y + box_css.h &&
        other.y + other.h > box_css.y,
    )
    .map((other) => other.x - COLUMN_GAP - box_css.x);
  return Math.max(box_css.w, Math.min(Number.POSITIVE_INFINITY, ...edges));
}
