import { describe, expect, it } from 'vitest';
import {
  nextSettings,
  NOTHING_LOADED,
  shownSettings,
  type SettingsEvent,
  type SettingsState,
} from './settingsState';
import type { AppError, Settings } from './types';

const base: Settings = {
  schemaVersion: 2,
  targetLanguage: 'tr',
  sourceLanguage: null,
  hotkey: 'Alt+Shift+T',
  resultDisplayMode: 'both',
  provider: 'mymemory',
  llmEndpoint: null,
  llmModel: null,
  libretranslateEndpoint: null,
  mymemoryEmail: null,
  startWithWindows: false,
  theme: 'system',
  uiLanguage: 'system',
  textScale: 100,
  keepPanel: false,
  logLevel: 'info',
};
const error: AppError = { code: 'INTERNAL', message: 'The setting could not be saved.' };

const after = (...events: SettingsEvent[]): SettingsState =>
  events.reduce(nextSettings, nextSettings(NOTHING_LOADED, { kind: 'loaded', settings: base }));

describe('settings of a window', () => {
  it('shows a change at once, before the core has answered', () => {
    const state = after({ kind: 'sent', id: 1, changes: { theme: 'dark' } });
    expect(shownSettings(state)?.theme).toBe('dark');
    expect(state.stored?.theme).toBe('system');
  });

  it('takes over what was changed elsewhere, and keeps its own change on the way', () => {
    // A+ in the panel while a theme is being saved here: neither may undo the other.
    const state = after(
      { kind: 'sent', id: 1, changes: { theme: 'dark' } },
      { kind: 'changed', settings: { ...base, textScale: 150 } },
    );
    expect(shownSettings(state)).toEqual({ ...base, textScale: 150, theme: 'dark' });
  });

  it('does not flicker when two changes are answered one after the other', () => {
    const first = after(
      { kind: 'sent', id: 1, changes: { theme: 'dark' } },
      { kind: 'sent', id: 2, changes: { provider: 'deepl' } },
      { kind: 'stored', id: 1, settings: { ...base, theme: 'dark' } },
    );
    expect(shownSettings(first)?.provider).toBe('deepl');
    const second = nextSettings(first, {
      kind: 'stored',
      id: 2,
      settings: { ...base, theme: 'dark', provider: 'deepl' },
    });
    expect(second.pending).toEqual([]);
    expect(shownSettings(second)?.theme).toBe('dark');
  });

  it('goes back to what is in force when a change fails, and says why', () => {
    const state = after(
      { kind: 'sent', id: 1, changes: { theme: 'dark' } },
      { kind: 'failed', id: 1, error },
    );
    expect(shownSettings(state)?.theme).toBe('system');
    expect(state.error).toBe(error);
    expect(
      nextSettings(state, { kind: 'stored', id: 2, settings: base }).error,
      'the next success clears it',
    ).toBeNull();
  });

  it('shows what the core repaired, not what was sent', () => {
    const state = after(
      { kind: 'sent', id: 1, changes: { textScale: 130 } },
      { kind: 'stored', id: 1, settings: base },
    );
    expect(shownSettings(state)?.textScale).toBe(100);
  });

  it('does not let a late first answer undo a newer change', () => {
    const changed = nextSettings(NOTHING_LOADED, {
      kind: 'changed',
      settings: { ...base, theme: 'light' },
    });
    const state = nextSettings(changed, { kind: 'loaded', settings: base });
    expect(shownSettings(state)?.theme).toBe('light');
  });

  it('takes over what a command of its own reported', () => {
    const state = after({ kind: 'known', changes: { startWithWindows: true } });
    expect(shownSettings(state)?.startWithWindows).toBe(true);
  });
});
