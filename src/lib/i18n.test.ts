import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { MESSAGES, resolveUiLanguage, setLanguage, split, t, type MessageKey } from './i18n';

const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

/** Words that are the same in both languages, on purpose. */
const SAME_IN_BOTH: readonly MessageKey[] = ['field.model'];

describe('MESSAGES', () => {
  const keys = Object.keys(MESSAGES.en) as MessageKey[];

  it('has every key in Turkish, non-empty', () => {
    for (const key of keys) expect(MESSAGES.tr[key].trim(), key).not.toBe('');
  });

  it('is actually translated, not copied', () => {
    for (const key of keys) {
      if (SAME_IN_BOTH.includes(key)) continue;
      expect(MESSAGES.tr[key], key).not.toBe(MESSAGES.en[key]);
    }
  });

  it('keeps the same placeholders in both languages', () => {
    for (const key of keys) {
      expect(placeholders(MESSAGES.tr[key]), key).toEqual(placeholders(MESSAGES.en[key]));
    }
  });
});

describe('resolveUiLanguage', () => {
  it('honours an explicit choice', () => {
    expect(resolveUiLanguage('tr', 'en-US')).toBe('tr');
    expect(resolveUiLanguage('en', 'tr-TR')).toBe('en');
  });

  it('follows Windows, and falls back to English', () => {
    expect(resolveUiLanguage('system', 'tr')).toBe('tr');
    expect(resolveUiLanguage('system', 'de-DE')).toBe('en');
    expect(resolveUiLanguage('system', '')).toBe('en');
  });
});

describe('t', () => {
  // Never the host's locale: Node reports the machine's language.
  beforeEach(() => setLanguage('en'));
  afterEach(() => setLanguage('en'));

  it('fills placeholders and switches language live', () => {
    expect(t('result.alreadyIn', { language: 'Türkçe' })).toBe('This text is already in Türkçe.');
    setLanguage('tr');
    expect(t('result.alreadyIn', { language: 'Türkçe' })).toBe('Bu yazı zaten Türkçe.');
  });

  it('leaves an unfilled placeholder visible rather than printing "undefined"', () => {
    expect(t('ocr.canRead')).toContain('{list}');
  });
});

describe('split', () => {
  beforeEach(() => setLanguage('en'));
  afterEach(() => setLanguage('en'));

  it('gives text and placeholders in the order of the language', () => {
    expect(split('start.tryKeys')[1]).toEqual({ slot: 'keys' });
    setLanguage('tr');
    expect(split('start.tryKeys')[0]).toEqual({ slot: 'keys' });
  });

  it('loses nothing of the message', () => {
    for (const key of Object.keys(MESSAGES.en) as MessageKey[]) {
      const whole = split(key)
        .map((part) => ('slot' in part ? `{${part.slot}}` : part.text))
        .join('');
      expect(whole, key).toBe(MESSAGES.en[key]);
    }
  });
});
