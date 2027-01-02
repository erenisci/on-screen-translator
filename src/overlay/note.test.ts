import { beforeEach, describe, expect, it } from 'vitest';
import { setLanguage } from '../lib/i18n';
import type { AppError, TranslatedLine, TranslateResult } from '../lib/types';
import { faultNote, opensPanel, resultNote, workingNote } from './note';

const line: TranslatedLine = {
  bbox: { x: 0, y: 0, w: 10, h: 10 },
  source: 'a',
  translated: 'b',
  confidence: null,
  lineHeight: 10,
  background: null,
  room: { above: 0, right: 0, below: 0, inkAbove: 0, inkBelow: 0 },
};
const result = (more: Partial<TranslateResult> = {}): TranslateResult => ({
  sourceLang: 'en',
  targetLang: 'tr',
  lines: [line],
  fullSource: 'a',
  fullTranslation: 'b',
  alignmentOk: true,
  sameLanguage: false,
  provider: 'mymemory',
  error: null,
  timings: { ocrMs: 1, translateMs: 1, totalMs: 2 },
  ...more,
});
const error: AppError = { code: 'PROVIDER_UNAVAILABLE', message: 'No connection.' };

beforeEach(() => setLanguage('en'));

describe('what hangs on the box', () => {
  it('is the bar for a result without a panel, and nothing beside one', () => {
    expect(resultNote(result(), false)).toEqual({ kind: 'bar' });
    expect(resultNote(result(), true)).toBeNull();
  });

  it('says nothing twice when the translation failed', () => {
    expect(resultNote(result({ error, lines: [] }), true)).toBeNull();
  });

  it('says what failed and the way back once that panel was closed', () => {
    expect(resultNote(result({ error, lines: [] }), false)).toMatchObject({
      title: 'No connection.',
      action: 'show_panel',
    });
  });

  it('names the language a text is already in, and the way to another one', () => {
    const same = result({ sameLanguage: true, lines: [], fullTranslation: '' });
    expect(resultNote(same, true)).toMatchObject({
      title: 'This text is already in Turkish.',
      action: null,
    });
    expect(resultNote(same, false)).toMatchObject({ action: 'show_panel' });
  });

  it('points to the panel when nothing is drawn on the text', () => {
    for (const other of [{ lines: [] }, { alignmentOk: false }]) {
      expect(resultNote(result(other), true)).toMatchObject({
        title: 'The translation is in the panel.',
      });
    }
  });

  it('has a button only for a missing reading language', () => {
    expect(faultNote(error)).toMatchObject({ action: null, title: 'No connection.' });
    expect(faultNote({ ...error, remedy: 'open_language_settings' })).toMatchObject({
      action: 'open_language_settings',
    });
  });

  it('says how to stop while working', () => {
    expect(workingNote('translate')).toMatchObject({
      title: 'Translating…',
      help: 'Esc to cancel',
    });
  });
});

describe('opensPanel', () => {
  it('follows the mode, and opens for a fault in any', () => {
    expect(opensPanel(result(), 'both')).toBe(true);
    expect(opensPanel(result(), 'overlay')).toBe(false);
    expect(opensPanel(result({ error }), 'overlay')).toBe(true);
    expect(opensPanel(result({ alignmentOk: false }), 'overlay')).toBe(true);
    expect(opensPanel(result({ sameLanguage: true, alignmentOk: false }), 'overlay')).toBe(false);
  });
});
