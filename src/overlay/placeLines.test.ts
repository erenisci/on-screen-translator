import { describe, expect, it } from 'vitest';
import type { OverlayView } from '../lib/coords';
import type { TranslatedLine } from '../lib/types';
import { INK_BELOW_LINE_TOP } from './inkHeight';
import { LINE_HEIGHT, PAD_X, PAD_Y, placeLines } from './placeLines';

const view: OverlayView = { virtualBounds: { x: 0, y: 0, w: 1920, h: 1080 }, scaleFactor: 1 };
/** Every letter half as wide as the font size. */
const measure = (text: string, fontPx: number) => text.length * fontPx * 0.5;

const room = (right: number) => ({ above: 6, right, below: 6, inkAbove: 0, inkBelow: 0 });

/** A paragraph in a 30 px font: ink 29 px high, one line every 40 px. */
function paragraph(lines: number, translated: string, y = 100, w = 600): TranslatedLine {
  return {
    source: 'Press E to open your inventory',
    translated,
    bbox: { x: 50, y, w, h: (lines - 1) * 40 + 29 },
    lineHeight: 29,
    background: null,
    room: room(0),
  } as unknown as TranslatedLine;
}

describe('placeLines', () => {
  it('draws the translation as large as the original when there is room', () => {
    for (const lines of [1, 2, 3]) {
      const [placed] = placeLines([paragraph(lines, 'a short one')], view, 100, measure);
      expect(placed?.fit.fontPx).toBe(29);
    }
  });

  it('keeps that size for a translation that fills as many lines', () => {
    const [placed] = placeLines([paragraph(3, 'word '.repeat(22).trim())], view, 100, measure);
    expect(placed?.fit.lines).toHaveLength(3);
    expect(placed?.fit.fontPx).toBe(29);
  });

  it('puts letters where the letters of the original were', () => {
    const [placed] = placeLines([paragraph(2, 'a short one')], view, 100, measure);
    const firstInk = placed!.textTop_css + placed!.fit.fontPx * INK_BELOW_LINE_TOP;
    expect(Math.abs(firstInk - 100)).toBeLessThanOrEqual(1);
    expect(placed!.rect_css.x + PAD_X).toBe(50);
  });

  it('hides the whole original, however small the translation became', () => {
    const long = 'word '.repeat(60).trim();
    for (const text of ['a', long]) {
      const [placed] = placeLines([paragraph(2, text)], view, 100, measure);
      const { y, h } = placed!.rect_css;
      expect(y).toBeLessThanOrEqual(100);
      expect(y + h).toBeGreaterThanOrEqual(100 + 69);
      const { fit, textTop_css } = placed!;
      const baseline = textTop_css + ((fit.lines.length - 1) * LINE_HEIGHT + 1) * fit.fontPx;
      expect(y + h).toBeGreaterThanOrEqual(baseline);
    }
  });

  it('does not reach into the line above at ordinary spacing', () => {
    const placed = placeLines(
      [paragraph(1, 'one', 100), paragraph(1, 'two', 140)],
      view,
      100,
      measure,
    );
    // Not pushed at all.
    expect(placed[1]!.rect_css.y + PAD_Y).toBe(140);
  });

  /** One short text, 13 px high. */
  function cell(source: string, translated: string, x: number, y: number, more = {}) {
    return {
      source,
      translated,
      bbox: { x, y, w: source.length * 7, h: 13 },
      lineHeight: 13,
      background: null,
      room: room(30),
      ...more,
    } as unknown as TranslatedLine;
  }

  it('keeps every cell of a table in its own row', () => {
    const table = Array.from({ length: 20 }, () => 'Colour').flatMap((name, row) => [
      cell(name, 'Durum', 30, 100 + row * 20),
      // Measured a pixel or two lower, as it happens.
      cell('Out of stock', 'Stokta yok', 150, 101 + row * 20),
      cell('Notify me', 'Bana haber ver', 340, 102 + row * 20),
    ]);
    for (const { line, rect_css } of placeLines(table, view, 100, measure)) {
      expect(rect_css.y + PAD_Y).toBe(line.bbox.y);
    }
  });

  it('cuts no word without a sign', () => {
    const texts = ['Seçenekler', 'Kontroller', 'Afyonkarahisarlılaştıramadıklarımız'];
    for (const textScale of [100, 150, 200]) {
      const placed = placeLines(
        texts.map((text, i) => cell('Menu', text, 30, 100 + i * 60)),
        view,
        textScale,
        measure,
      );
      for (const { fit, rect_css } of placed) {
        for (const text of fit.lines) {
          expect(measure(text, fit.fontPx)).toBeLessThanOrEqual(rect_css.w - 2 * PAD_X);
        }
        expect(fit.clipped).toBe(fit.lines.some((text) => text.endsWith('…')));
      }
    }
  });

  it('takes the empty ground at the right before it makes letters smaller', () => {
    const text = 'Farklı kaydet';
    const [tight] = placeLines(
      [cell('Save as', text, 30, 100, { room: room(0) })],
      view,
      100,
      measure,
    );
    const [free] = placeLines(
      [cell('Save as', text, 30, 100, { room: room(90) })],
      view,
      100,
      measure,
    );
    expect(tight!.fit.fontPx).toBeLessThan(free!.fit.fontPx);
    expect(free!.fit.fontPx).toBe(17);
    expect(free!.fit.lines).toHaveLength(1);
    // No wider than it has to be.
    expect(free!.rect_css.w).toBeLessThan(7 * 7 + 90);
  });

  it('draws the entries of one menu in one size and from one edge', () => {
    const placed = placeLines(
      [
        cell('New game', 'Yeni oyun', 32, 100, { lineHeight: 16 }),
        cell('Load game', 'Oyun yükle', 30, 130, { lineHeight: 17 }),
        cell('Controls', 'Kontroller', 34, 160, { lineHeight: 13 }),
        cell('Start', 'Başlangıç', 33, 30, {
          lineHeight: 30,
          bbox: { x: 33, y: 30, w: 200, h: 30 },
        }),
      ],
      view,
      100,
      measure,
    );
    const [title, ...entries] = placed;
    expect(new Set(entries.map(({ fit }) => fit.fontPx)).size).toBe(1);
    expect(new Set(entries.map(({ rect_css }) => rect_css.x)).size).toBe(1);
    expect(title!.fit.fontPx).toBeGreaterThan(30);
  });

  it('hides the original of a block that had to move', () => {
    const long = 'word '.repeat(40).trim();
    const placed = placeLines(
      [cell('First entry', long, 30, 100, { room: room(0) }), cell('Second', 'iki', 30, 122)],
      view,
      100,
      measure,
    );
    const second = placed[1]!;
    expect(second.rect_css.y).toBeGreaterThan(122);
    expect(second.cover_css).toMatchObject({ y: 122 - PAD_Y, h: 13 + 2 * PAD_Y });
  });

  it('does not bite into the bar above or below', () => {
    const [placed] = placeLines(
      [
        cell('Second guest', 'İkinci misafir', 30, 100, {
          room: { ...room(90), above: 1, below: 1 },
        }),
      ],
      view,
      100,
      measure,
    );
    for (const { y, h } of [placed!.rect_css, placed!.cover_css]) {
      expect([y, y + h]).toEqual([99, 114]);
    }
  });

  it('hides letters that reach out of their box', () => {
    const [placed] = placeLines(
      [cell('Options', 'Ayarlar', 30, 100, { room: { ...room(90), inkAbove: 4, inkBelow: 1 } })],
      view,
      100,
      measure,
    );
    const { y, h } = placed!.cover_css;
    expect([y, y + h]).toEqual([100 - 4 - PAD_Y, 113 + 1 + PAD_Y]);
    // The translation stays where it was.
    expect(placed!.rect_css.y).toBe(100 - PAD_Y);
  });
});
