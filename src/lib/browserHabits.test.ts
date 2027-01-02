import { describe, expect, it } from 'vitest';
import { isBrowserShortcut, type KeyPress } from './browserHabits';

const press = (key: string, more: Partial<KeyPress> = {}): KeyPress => ({
  key,
  code: /^[a-z]$/i.test(key) ? `Key${key.toUpperCase()}` : '',
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  metaKey: false,
  ...more,
});
const ctrl = (key: string, more: Partial<KeyPress> = {}) => press(key, { ctrlKey: true, ...more });

describe('isBrowserShortcut', () => {
  it('stops print, save, reload, find, source and downloads', () => {
    for (const key of ['p', 's', 'r', 'f', 'g', 'u', 'j']) {
      expect(isBrowserShortcut(ctrl(key)), key).toBe(true);
    }
    expect(isBrowserShortcut(press('F5'))).toBe(true);
    expect(isBrowserShortcut(ctrl('F5'))).toBe(true);
    expect(isBrowserShortcut(ctrl('R', { shiftKey: true }))).toBe(true);
  });

  it('stops zooming, on the number pad too', () => {
    for (const key of ['+', '-', '=', '0']) expect(isBrowserShortcut(ctrl(key)), key).toBe(true);
    expect(isBrowserShortcut(ctrl('Add', { code: 'NumpadAdd' }))).toBe(true);
  });

  it('knows the key on a keyboard without Latin letters', () => {
    expect(isBrowserShortcut(ctrl('з', { code: 'KeyP' }))).toBe(true);
  });

  it('leaves what belongs to text and to the app', () => {
    for (const key of ['c', 'v', 'x', 'a', 'z', 'y']) {
      expect(isBrowserShortcut(ctrl(key)), key).toBe(false);
    }
    for (const key of ['+', '-', 'p', 'Enter', 'Escape', 'Tab']) {
      expect(isBrowserShortcut(press(key)), key).toBe(false);
    }
  });

  it('leaves AltGr, which types letters', () => {
    // Polish ś is AltGr+S, and Windows reports AltGr as Ctrl+Alt.
    expect(isBrowserShortcut(ctrl('ś', { code: 'KeyS', altKey: true }))).toBe(false);
  });
});
