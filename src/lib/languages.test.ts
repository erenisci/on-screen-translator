import { describe, expect, it } from 'vitest';
import { LANGUAGES, languageLabel, languageName, normalizeLang } from './languages';

describe('normalizeLang mirrors lang::normalize in the core', () => {
  // The same cases as src-tauri/src/translate/lang.rs. If one side changes,
  // a language can be "different" on one side of the IPC and "the same" on
  // the other.
  it.each([
    ['en-US', 'en'],
    ['TR', 'tr'],
    [' pt_BR ', 'pt'],
    ['iw', 'he'],
    ['nb-NO', 'no'],
    ['zh-Hant-TW', 'zh-TW'],
    ['zh-HK', 'zh-TW'],
    ['zh-Hans-CN', 'zh'],
    ['zh', 'zh'],
  ])('%s -> %s', (input, expected) => {
    expect(normalizeLang(input)).toBe(expected);
  });
});

describe('LANGUAGES', () => {
  it('has no duplicate codes', () => {
    const codes = LANGUAGES.map((l) => l.code);
    expect(new Set(codes).size).toBe(codes.length);
  });

  it('uses only canonical codes', () => {
    for (const language of LANGUAGES) {
      expect(normalizeLang(language.code)).toBe(language.code);
    }
  });

  it('includes the languages a first run is most likely to need', () => {
    for (const code of ['en', 'tr', 'de', 'fr', 'es', 'ru', 'ar', 'ja', 'zh', 'ko']) {
      expect(LANGUAGES.some((l) => l.code === code)).toBe(true);
    }
  });
});

describe('labels', () => {
  it('leads with the language’s own name', () => {
    expect(languageLabel('tr-TR')).toBe('Türkçe — Turkish');
    expect(languageLabel('en')).toBe('English');
    expect(languageName('de')).toBe('Deutsch');
  });

  it('falls back to the tag for anything unknown', () => {
    expect(languageLabel('xx-YY')).toBe('xx-YY');
  });
});
