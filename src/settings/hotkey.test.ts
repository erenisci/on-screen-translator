import { describe, expect, it } from 'vitest';
import { acceleratorFromEvent, type KeyLike } from './hotkey';

const press = (code: string, mods: Partial<KeyLike> = {}): KeyLike => ({
  code,
  ctrlKey: false,
  shiftKey: false,
  altKey: false,
  metaKey: false,
  ...mods,
});

describe('acceleratorFromEvent', () => {
  it('builds the default binding', () => {
    expect(acceleratorFromEvent(press('KeyT', { ctrlKey: true, shiftKey: true }))).toBe(
      'Ctrl+Shift+T',
    );
  });

  it('orders modifiers the same way every time', () => {
    expect(
      acceleratorFromEvent(press('KeyQ', { shiftKey: true, altKey: true, ctrlKey: true })),
    ).toBe('Ctrl+Alt+Shift+Q');
  });

  it('waits while only modifiers are held', () => {
    expect(acceleratorFromEvent(press('ControlLeft', { ctrlKey: true }))).toBeNull();
    expect(acceleratorFromEvent(press('ShiftLeft', { shiftKey: true }))).toBeNull();
  });

  it('refuses a bare letter or Shift+letter, which would be stolen from every app', () => {
    expect(acceleratorFromEvent(press('KeyT'))).toBeNull();
    expect(acceleratorFromEvent(press('KeyT', { shiftKey: true }))).toBeNull();
  });

  it('allows function keys with any modifier', () => {
    expect(acceleratorFromEvent(press('F9', { shiftKey: true }))).toBe('Shift+F9');
    expect(acceleratorFromEvent(press('F9', { altKey: true }))).toBe('Alt+F9');
  });

  it('uses the physical key, so the layout does not matter', () => {
    // On a Turkish-Q keyboard `key` differs, `code` does not.
    expect(acceleratorFromEvent(press('KeyI', { ctrlKey: true, altKey: true }))).toBe('Ctrl+Alt+I');
    expect(acceleratorFromEvent(press('Digit2', { ctrlKey: true }))).toBe('Ctrl+2');
  });

  it('ignores keys it cannot name', () => {
    expect(acceleratorFromEvent(press('IntlBackslash', { ctrlKey: true }))).toBeNull();
  });
});
