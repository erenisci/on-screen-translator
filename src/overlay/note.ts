import { t } from '../lib/i18n';
import { languageName } from '../lib/languages';
import type { AppError, ProgressEvent, TranslateResult } from '../lib/types';

export type NoteAction = 'show_panel' | 'open_language_settings';

/** What hangs on the box: the bar of a result, a note, or nothing. */
export type Attachment =
  | { kind: 'bar' }
  | { kind: 'note'; title: string; help: string | null; action: NoteAction | null }
  | null;

const note = (title: string, help?: string | null, action: NoteAction | null = null) =>
  ({ kind: 'note', title, help: help ?? null, action }) as const;

/** While the text is read and translated. Only shown when it takes longer (NFR-P2). */
export function workingNote(stage: ProgressEvent['stage']): Attachment {
  return note(
    t(stage === 'ocr' ? 'overlay.reading' : 'overlay.translating'),
    t('overlay.cancel', { esc: 'Esc' }),
  );
}

/** FR-35: the box stays, with what happened and what to do. */
export function faultNote(error: AppError): Attachment {
  return note(
    error.message,
    error.action,
    error.remedy === 'open_language_settings' ? error.remedy : null,
  );
}

/**
 * Whatever came out, the person is told where it is. A capture that ends with
 * nothing on the screen reads as broken.
 */
export function resultNote(result: TranslateResult, panelOpen: boolean): Attachment {
  const action = panelOpen ? null : 'show_panel';
  // Message, button and original stand in the panel, which opens then. Said
  // once, and here only if that panel was closed.
  if (result.error) {
    return panelOpen ? null : note(result.error.message, result.error.action, action);
  }
  if (result.sameLanguage) {
    return note(
      t('result.alreadyIn', { language: languageName(result.targetLang) }),
      t('overlay.otherLanguage'),
      action,
    );
  }
  // TD-06: what could not be matched to its place is not drawn in a wrong one.
  if (!isDrawn(result)) return note(t('overlay.inPanel'), null, action);
  return panelOpen ? null : { kind: 'bar' };
}

export function isDrawn(result: TranslateResult): boolean {
  return !result.error && !result.sameLanguage && result.alignmentOk && result.lines.length > 0;
}

/** The modes and results for which the core opens the panel by itself. */
export function opensPanel(result: TranslateResult, mode: string): boolean {
  return (
    mode !== 'overlay' || result.error !== null || (!result.alignmentOk && !result.sameLanguage)
  );
}
