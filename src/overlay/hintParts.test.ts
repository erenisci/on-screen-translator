import { afterEach, describe, expect, it } from 'vitest';
import { setLanguage } from '../lib/i18n';
import { hintParts } from './hintParts';

describe('hintParts', () => {
  afterEach(() => setLanguage('en'));

  it('separates at the dots and keeps the keys in their part', () => {
    setLanguage('en');
    expect(hintParts('overlay.hint.draw')).toEqual([
      [{ text: 'Drag a box around the text' }],
      [{ slot: 'esc' }, { text: ' to cancel' }],
    ]);
  });

  it('keeps the word order of the language', () => {
    setLanguage('tr');
    expect(hintParts('overlay.hint.draw')[1]).toEqual([
      { text: 'Vazgeçmek için ' },
      { slot: 'esc' },
    ]);
    expect(hintParts('overlay.hint.result')).toHaveLength(4);
  });
});
