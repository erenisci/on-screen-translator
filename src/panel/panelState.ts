import type { AppError, PanelContent, TranslateResult } from '../lib/types';

/**
 * What the panel shows. Pure, because of one rule: a translation that is there
 * is never thrown away for one that failed (invariant 9).
 */
export interface PanelState {
  /** The result on show. Its own `error` is set when nothing could be translated. */
  result: TranslateResult | null;
  /** The earlier translation is still on show, and this language did not work. */
  failedChange: { target: string; error: AppError } | null;
  /** There is no result at all: the screen could not be captured. */
  fault: AppError | null;
}

export const EMPTY_PANEL: PanelState = { result: null, failedChange: null, fault: null };

export function withResult(state: PanelState, next: TranslateResult): PanelState {
  const before = state.result;
  const sameText = before !== null && before.fullSource === next.fullSource;
  if (next.error && sameText && !before.error) {
    return {
      result: before,
      failedChange: { target: next.targetLang, error: next.error },
      fault: null,
    };
  }
  return { result: next, failedChange: null, fault: null };
}

/** No answer at all to a change of language, not even a failed one. */
export function withRejection(state: PanelState, target: string, error: AppError): PanelState {
  if (!state.result) return { ...state, fault: error };
  if (state.result.error) return { ...state, result: { ...state.result, error } };
  return { ...state, failedChange: { target, error } };
}

export function withFault(fault: AppError): PanelState {
  return { ...EMPTY_PANEL, fault };
}

/** The first question of a new panel. An event that came before the answer is newer. */
export function withContent(state: PanelState, content: PanelContent): PanelState {
  if (state.result || state.fault) return state;
  if (content.result) return withResult(state, content.result);
  return content.fault ? withFault(content.fault) : state;
}
