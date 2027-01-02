import type { AppError, Settings } from './types';

/**
 * What a window knows of the settings. Pure, because this is where values got
 * lost: a window that wrote back what it had loaded undid a change made in
 * another one. Now a window sends only its own change, and shows
 *
 *     what the core stored last  +  its own changes still on their way.
 *
 * A change that fails is simply no longer on its way, so the control goes back
 * to what is really in force.
 */
export interface SettingsState {
  stored: Settings | null;
  pending: readonly { id: number; changes: Partial<Settings> }[];
  error: AppError | null;
}

export type SettingsEvent =
  /** The answer to the first question. Older than any event that came before it. */
  | { kind: 'loaded'; settings: Settings }
  /** Somebody changed something: this window, another one, a key on the overlay. */
  | { kind: 'changed'; settings: Settings }
  | { kind: 'sent'; id: number; changes: Partial<Settings> }
  | { kind: 'stored'; id: number; settings: Settings }
  | { kind: 'failed'; id: number; error: AppError }
  /** A command of its own (shortcut, start with Windows) told what is in force. */
  | { kind: 'known'; changes: Partial<Settings> }
  | { kind: 'fault'; error: AppError };

export const NOTHING_LOADED: SettingsState = { stored: null, pending: [], error: null };

export function nextSettings(state: SettingsState, event: SettingsEvent): SettingsState {
  const without = (id: number) => state.pending.filter((change) => change.id !== id);
  switch (event.kind) {
    case 'loaded':
      return state.stored ? state : { ...state, stored: event.settings };
    case 'changed':
      return { ...state, stored: event.settings };
    case 'sent':
      return { ...state, pending: [...state.pending, { id: event.id, changes: event.changes }] };
    case 'stored':
      return { stored: event.settings, pending: without(event.id), error: null };
    case 'failed':
      return { ...state, pending: without(event.id), error: event.error };
    case 'known':
      return {
        ...state,
        stored: state.stored && { ...state.stored, ...event.changes },
        error: null,
      };
    case 'fault':
      return { ...state, error: event.error };
  }
}

/** What the controls show. */
export function shownSettings(state: SettingsState): Settings | null {
  if (!state.stored) return null;
  return state.pending.reduce<Settings>(
    (settings, { changes }) => ({ ...settings, ...changes }),
    state.stored,
  );
}
