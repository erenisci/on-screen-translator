import { describe, expect, it } from 'vitest';
import type { KeyPress } from './browserHabits';
import { commandFor } from './commands';

const press = (key: string, more: Partial<KeyPress> = {}): KeyPress => ({
  key,
  code: '',
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  metaKey: false,
  ...more,
});

describe('commandFor', () => {
  it('closes, repeats, and changes the size', () => {
    expect(commandFor(press('Escape'))).toBe('close');
    expect(commandFor(press('Enter'))).toBe('sameArea');
    expect(commandFor(press('+', { shiftKey: true }))).toBe('larger');
    expect(commandFor(press('='))).toBe('larger');
    expect(commandFor(press('-'))).toBe('smaller');
  });

  it('copies the translation, and with Shift the original', () => {
    expect(commandFor(press('c', { ctrlKey: true }))).toBe('copyTranslation');
    expect(commandFor(press('C', { ctrlKey: true, shiftKey: true }))).toBe('copyOriginal');
    expect(commandFor(press('с', { code: 'KeyC', ctrlKey: true }))).toBe('copyTranslation');
  });

  it('does nothing for letters, and for keys held with Ctrl, Alt or Win', () => {
    expect(commandFor(press('c'))).toBeNull();
    expect(commandFor(press('+', { ctrlKey: true }))).toBeNull();
    expect(commandFor(press('Enter', { altKey: true }))).toBeNull();
    expect(commandFor(press('c', { ctrlKey: true, altKey: true }))).toBeNull();
  });
});
