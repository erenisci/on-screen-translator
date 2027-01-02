import { useCallback, useEffect, useRef, useState } from 'react';
import { announce } from './announce';
import { t } from './i18n';
import { copyToClipboard, toAppError } from './ipc';
import type { AppError } from './types';

/** How long "Copied" stands where it was pressed. */
const COPIED_MS = 1200;

export type Copied = 'translation' | 'original';

/** Copying, for buttons and keys alike, and the answer at the place of the button. */
export function useCopy() {
  const [copied, setCopied] = useState<Copied | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const timer = useRef(0);
  useEffect(() => () => window.clearTimeout(timer.current), []);

  const copy = useCallback((what: Copied, text: string) => {
    copyToClipboard(text)
      .then(() => {
        setError(null);
        setCopied(what);
        announce(
          t(what === 'translation' ? 'announce.copiedTranslation' : 'announce.copiedOriginal'),
        );
        window.clearTimeout(timer.current);
        timer.current = window.setTimeout(() => setCopied(null), COPIED_MS);
      })
      .catch((thrown: unknown) => setError(toAppError(thrown)));
  }, []);
  const clearError = useCallback(() => setError(null), []);

  return { copied, error, copy, clearError };
}
