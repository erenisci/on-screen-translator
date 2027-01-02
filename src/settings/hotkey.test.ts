import { describe, expect, it } from 'vitest';
import { recordKey, type KeyLike } from './hotkey';

const press = (code: string, mods: Partial<KeyLike> = {}): KeyLike => ({
  code,
  ctrlKey: false,
  shiftKey: false,
  altKey: false,
  metaKey: false,
  ...mods,
});
const shortcut = (accelerator: string) => ({ kind: 'shortcut', accelerator });

describe('recordKey', () => {
  it('builds the default shortcut', () => {
    expect(recordKey(press('KeyT', { altKey: true, shiftKey: true }))).toEqual(
      shortcut('Alt+Shift+T'),
    );
  });

  it('orders modifiers the same way every time', () => {
    expect(recordKey(press('KeyQ', { shiftKey: true, altKey: true, ctrlKey: true }))).toEqual(
      shortcut('Ctrl+Alt+Shift+Q'),
    );
    expect(recordKey(press('Space', { metaKey: true }))).toEqual(shortcut('Super+Space'));
  });

  it('waits while only modifiers are held', () => {
    expect(recordKey(press('ControlLeft', { ctrlKey: true })).kind).toBe('waiting');
    expect(recordKey(press('ShiftRight', { shiftKey: true })).kind).toBe('waiting');
    expect(recordKey(press('MetaLeft', { metaKey: true })).kind).toBe('waiting');
  });

  it('refuses a key without Ctrl, Alt or Win, and names what was pressed', () => {
    expect(recordKey(press('KeyT'))).toEqual({ kind: 'needsModifier', keys: 'T' });
    expect(recordKey(press('F5'))).toEqual({ kind: 'needsModifier', keys: 'F5' });
    expect(recordKey(press('F9', { shiftKey: true }))).toEqual({
      kind: 'needsModifier',
      keys: 'Shift+F9',
    });
  });

  it('allows function keys with a modifier', () => {
    expect(recordKey(press('F9', { altKey: true }))).toEqual(shortcut('Alt+F9'));
  });

  it('uses the physical key, so the layout does not matter', () => {
    // On a Turkish-Q keyboard `key` differs, `code` does not.
    expect(recordKey(press('KeyI', { ctrlKey: true, altKey: true }))).toEqual(
      shortcut('Ctrl+Alt+I'),
    );
    expect(recordKey(press('Digit2', { ctrlKey: true }))).toEqual(shortcut('Ctrl+2'));
  });

  it('says so for a key it cannot name', () => {
    expect(recordKey(press('IntlBackslash', { ctrlKey: true })).kind).toBe('unusable');
    expect(recordKey(press('ArrowUp')).kind).toBe('unusable');
  });

  it('keeps the old keys on Esc', () => {
    expect(recordKey(press('Escape')).kind).toBe('cancelled');
    expect(recordKey(press('Escape', { ctrlKey: true })).kind).toBe('unusable');
  });
});
