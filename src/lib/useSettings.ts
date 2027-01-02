import { useCallback, useEffect, useMemo, useReducer, useRef } from 'react';
import { resolveUiLanguage, setLanguage, windowLanguage } from './i18n';
import { getSettings, onSettingsChanged, toAppError, updateSettings } from './ipc';
import { nextSettings, NOTHING_LOADED, shownSettings } from './settingsState';
import type { AppError, Settings } from './types';

let lastId = 0;
/** Everything this window writes, one after the other: an address before the key that belongs to it. */
let queue: Promise<unknown> = Promise.resolve();

/** Runs `task` when everything written before is stored. */
export function inOrder<T>(task: () => Promise<T>): Promise<T> {
  const run = queue.then(task);
  queue = run.catch(() => undefined);
  return run;
}

/** Waits for what was written so far, without holding up what comes next. */
export const written = (): Promise<unknown> => queue;

export interface SettingsHandle {
  /** `null` until the core has answered. */
  settings: Settings | null;
  error: AppError | null;
  /** Shown at once; stored and told to every window by the core. */
  change: (changes: Partial<Settings>) => void;
  /** What a command of its own reported as in force. */
  known: (changes: Partial<Settings>) => void;
  fault: (error: AppError) => void;
}

export function useSettings(): SettingsHandle {
  const [state, dispatch] = useReducer(nextSettings, NOTHING_LOADED);

  useEffect(() => {
    const pending = onSettingsChanged((settings) => dispatch({ kind: 'changed', settings }));
    getSettings()
      .then((settings) => dispatch({ kind: 'loaded', settings }))
      .catch((thrown: unknown) => dispatch({ kind: 'fault', error: toAppError(thrown) }));
    return () => {
      void pending.then((unlisten) => unlisten());
    };
  }, []);

  const change = useCallback((changes: Partial<Settings>) => {
    const id = ++lastId;
    dispatch({ kind: 'sent', id, changes });
    inOrder(() => updateSettings(changes))
      .then((settings) => dispatch({ kind: 'stored', id, settings }))
      .catch((thrown: unknown) => dispatch({ kind: 'failed', id, error: toAppError(thrown) }));
  }, []);
  const known = useCallback(
    (changes: Partial<Settings>) => dispatch({ kind: 'known', changes }),
    [],
  );
  const fault = useCallback((error: AppError) => dispatch({ kind: 'fault', error }), []);

  // The same object until something changes: effects depend on it.
  const settings = useMemo(() => shownSettings(state), [state]);
  // ADR-0009: the language of the app applies at once, in every open window.
  // Set before the children render, so that the whole picture reads it.
  if (settings) setLanguage(resolveUiLanguage(settings.uiLanguage, windowLanguage().system));

  return { settings, error: state.error, change, known, fault };
}

/** The latest value of `value`, for listeners that are added once. */
export function useLatest<T>(value: T): { readonly current: T } {
  const ref = useRef(value);
  ref.current = value;
  return ref;
}
