import { describe, expect, it } from 'vitest';
import type { AppError, TranslateResult } from '../lib/types';
import {
  EMPTY_PANEL,
  withContent,
  withFault,
  withRejection,
  withResult,
  type PanelState,
} from './panelState';

const result = (more: Partial<TranslateResult> = {}): TranslateResult => ({
  sourceLang: 'en',
  targetLang: 'tr',
  lines: [],
  fullSource: 'The lamp is out.',
  fullTranslation: 'Lamba sönük.',
  alignmentOk: true,
  sameLanguage: false,
  provider: 'mymemory',
  error: null,
  timings: { ocrMs: 1, translateMs: 1, totalMs: 2 },
  ...more,
});
const error: AppError = { code: 'PROVIDER_RATE_LIMIT', message: 'busy', remedy: 'try_again' };
const failed = (target: string) => result({ targetLang: target, fullTranslation: '', error });
const shown: PanelState = withResult(EMPTY_PANEL, result());

describe('what the panel shows', () => {
  it('keeps the earlier translation when another language fails', () => {
    const state = withResult(shown, failed('de'));
    expect(state.result?.fullTranslation).toBe('Lamba sönük.');
    expect(state.failedChange).toEqual({ target: 'de', error });
  });

  it('clears that fault with the next good result', () => {
    const state = withResult(withResult(shown, failed('de')), result({ targetLang: 'de' }));
    expect(state.failedChange).toBeNull();
    expect(state.result?.targetLang).toBe('de');
  });

  it('shows the original alone when there was no translation to keep', () => {
    const state = withResult(EMPTY_PANEL, failed('tr'));
    expect(state.result?.error).toBe(error);
    expect(state.result?.fullSource).toBe('The lamp is out.');
    expect(state.failedChange).toBeNull();
  });

  it('never shows the translation of another text', () => {
    const next = { ...failed('tr'), fullSource: 'Another text.' };
    expect(withResult(shown, next).result).toBe(next);
  });

  it('keeps everything when the question itself fails', () => {
    expect(withRejection(shown, 'de', error).result).toBe(shown.result);
    expect(withRejection(shown, 'de', error).failedChange?.target).toBe('de');
    const again = withRejection(withResult(EMPTY_PANEL, failed('tr')), 'tr', error);
    expect(again.result?.fullSource).toBe('The lamp is out.');
  });

  it('shows a capture that failed without the result before it', () => {
    expect(withFault(error)).toEqual({ result: null, failedChange: null, fault: error });
    expect(withResult(withFault(error), result()).fault).toBeNull();
  });

  it('does not let the first answer undo a newer event', () => {
    expect(withContent(shown, { result: null, fault: error })).toBe(shown);
    expect(withContent(EMPTY_PANEL, { result: null, fault: error }).fault).toBe(error);
    expect(withContent(EMPTY_PANEL, { result: result(), fault: null }).result).not.toBeNull();
  });
});
