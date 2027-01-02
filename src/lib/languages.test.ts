import { beforeEach, describe, expect, it } from 'vitest';
import { setLanguage } from './i18n';
import {
  LANGUAGES,
  languageChoices,
  languageLabel,
  languageList,
  languageName,
  normalizeLang,
} from './languages';

// The default label language is the interface's; pin it, or these tests
// would follow the language of the machine running them.
beforeEach(() => setLanguage('en'));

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

describe('languageName', () => {
  it('is the name in the interface language', () => {
    expect(languageName('tr-TR')).toBe('Turkish');
    expect(languageName('de', 'tr')).toBe('Almanca');
    expect(languageName('tr', 'tr')).toBe('Türkçe');
  });

  it('falls back to the tag for anything unknown', () => {
    expect(languageName('xx-YY')).toBe('xx-YY');
  });
});

describe('languageLabel', () => {
  it('adds the language’s own name, for who reads neither English nor Turkish', () => {
    expect(languageLabel('de', 'en')).toBe('German — Deutsch');
    expect(languageLabel('de', 'tr')).toBe('Almanca — Deutsch');
  });

  it('does not repeat a name that is the same both ways', () => {
    expect(languageLabel('tr', 'tr')).toBe('Türkçe');
    expect(languageLabel('en', 'en')).toBe('English');
  });

  it('shows an unknown tag as it is', () => {
    expect(languageLabel('xx-YY', 'tr')).toBe('xx-YY');
  });
});

describe('lists', () => {
  it('are in the order of the interface language', () => {
    const names = languageChoices('tr').map((choice) => choice.name);
    expect(names).toHaveLength(LANGUAGES.length);
    expect(names.indexOf('Çekçe')).toBeLessThan(names.indexOf('Danca'));
    expect(names.indexOf('Almanca')).toBeLessThan(names.indexOf('İngilizce'));
  });

  it('are joined as the language does it', () => {
    expect(languageList(['en-US', 'tr'], 'en')).toBe('English and Turkish');
    expect(languageList(['en-US', 'tr'], 'tr')).toBe('İngilizce ve Türkçe');
  });
});
