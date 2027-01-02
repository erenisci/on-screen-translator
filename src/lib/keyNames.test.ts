import { afterEach, describe, expect, it } from 'vitest';
import { setLanguage } from './i18n';
import { keyNames, keysText } from './keyNames';

describe('keyNames', () => {
  afterEach(() => setLanguage('en'));

  it('names keys as they are printed', () => {
    setLanguage('en');
    expect(keyNames('Alt+Shift+T')).toEqual(['Alt', 'Shift', 'T']);
    expect(keysText('Super+Space')).toBe('Win+Space');
    setLanguage('tr');
    expect(keysText('Ctrl+Space')).toBe('Ctrl+Boşluk');
  });

  it('has none for an empty shortcut', () => {
    expect(keyNames('')).toEqual([]);
  });
});
