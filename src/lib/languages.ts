import { getLanguage, type UiLang } from './i18n';

/**
 * The languages offered in the UI. Codes are the core's canonical form
 * (src-tauri/src/translate/lang.rs): ISO 639-1, plus "zh-TW" for Traditional
 * Chinese.
 *
 * A language is called by its name in the interface language everywhere ("This
 * text is already in Turkish"). Lists add its own name behind it: whoever reads
 * neither English nor Turkish looks for the word they would write themselves.
 */

export interface Language {
  code: string;
  /** The language's name for itself. */
  native: string;
  english: string;
}

export const LANGUAGES: readonly Language[] = [
  { code: 'af', native: 'Afrikaans', english: 'Afrikaans' },
  { code: 'ar', native: 'العربية', english: 'Arabic' },
  { code: 'az', native: 'Azərbaycanca', english: 'Azerbaijani' },
  { code: 'bg', native: 'Български', english: 'Bulgarian' },
  { code: 'bn', native: 'বাংলা', english: 'Bengali' },
  { code: 'ca', native: 'Català', english: 'Catalan' },
  { code: 'cs', native: 'Čeština', english: 'Czech' },
  { code: 'da', native: 'Dansk', english: 'Danish' },
  { code: 'de', native: 'Deutsch', english: 'German' },
  { code: 'el', native: 'Ελληνικά', english: 'Greek' },
  { code: 'en', native: 'English', english: 'English' },
  { code: 'es', native: 'Español', english: 'Spanish' },
  { code: 'et', native: 'Eesti', english: 'Estonian' },
  { code: 'fa', native: 'فارسی', english: 'Persian' },
  { code: 'fi', native: 'Suomi', english: 'Finnish' },
  { code: 'fr', native: 'Français', english: 'French' },
  { code: 'he', native: 'עברית', english: 'Hebrew' },
  { code: 'hi', native: 'हिन्दी', english: 'Hindi' },
  { code: 'hr', native: 'Hrvatski', english: 'Croatian' },
  { code: 'hu', native: 'Magyar', english: 'Hungarian' },
  { code: 'hy', native: 'Հայերեն', english: 'Armenian' },
  { code: 'id', native: 'Bahasa Indonesia', english: 'Indonesian' },
  { code: 'it', native: 'Italiano', english: 'Italian' },
  { code: 'ja', native: '日本語', english: 'Japanese' },
  { code: 'ka', native: 'ქართული', english: 'Georgian' },
  { code: 'kk', native: 'Қазақша', english: 'Kazakh' },
  { code: 'ko', native: '한국어', english: 'Korean' },
  { code: 'lt', native: 'Lietuvių', english: 'Lithuanian' },
  { code: 'lv', native: 'Latviešu', english: 'Latvian' },
  { code: 'mk', native: 'Македонски', english: 'Macedonian' },
  { code: 'ms', native: 'Bahasa Melayu', english: 'Malay' },
  { code: 'nl', native: 'Nederlands', english: 'Dutch' },
  { code: 'no', native: 'Norsk', english: 'Norwegian' },
  { code: 'pl', native: 'Polski', english: 'Polish' },
  { code: 'pt', native: 'Português', english: 'Portuguese' },
  { code: 'ro', native: 'Română', english: 'Romanian' },
  { code: 'ru', native: 'Русский', english: 'Russian' },
  { code: 'sk', native: 'Slovenčina', english: 'Slovak' },
  { code: 'sl', native: 'Slovenščina', english: 'Slovenian' },
  { code: 'sq', native: 'Shqip', english: 'Albanian' },
  { code: 'sr', native: 'Српски', english: 'Serbian' },
  { code: 'sv', native: 'Svenska', english: 'Swedish' },
  { code: 'th', native: 'ไทย', english: 'Thai' },
  { code: 'tl', native: 'Filipino', english: 'Filipino' },
  { code: 'tr', native: 'Türkçe', english: 'Turkish' },
  { code: 'uk', native: 'Українська', english: 'Ukrainian' },
  { code: 'ur', native: 'اردو', english: 'Urdu' },
  { code: 'uz', native: 'Oʻzbekcha', english: 'Uzbek' },
  { code: 'vi', native: 'Tiếng Việt', english: 'Vietnamese' },
  { code: 'zh', native: '中文（简体）', english: 'Chinese (Simplified)' },
  { code: 'zh-TW', native: '中文（繁體）', english: 'Chinese (Traditional)' },
];

/** Reduce any tag to the canonical form, mirroring `lang::normalize` in Rust. */
export function normalizeLang(tag: string): string {
  const lower = tag.trim().replace(/_/g, '-').toLowerCase();
  const [primary = '', ...rest] = lower.split('-');
  if (primary === 'zh') {
    return rest.some((p) => ['hant', 'tw', 'hk', 'mo'].includes(p)) ? 'zh-TW' : 'zh';
  }
  const aliases: Record<string, string> = { iw: 'he', in: 'id', nb: 'no', nn: 'no', fil: 'tl' };
  return aliases[primary] ?? primary;
}

/** "German" in an English interface, "Almanca" in a Turkish one; the tag if it is not on the list. */
export function languageName(tag: string, uiLang: UiLang = getLanguage()): string {
  const code = normalizeLang(tag);
  const found = LANGUAGES.find((l) => l.code === code);
  if (!found) return tag;
  return uiLang === 'en' ? found.english : (nameIn(uiLang, code) ?? found.english);
}

/** An entry of a list: "German — Deutsch", "Almanca — Deutsch", and only "English" for English. */
export function languageLabel(tag: string, uiLang: UiLang = getLanguage()): string {
  const name = languageName(tag, uiLang);
  const native = LANGUAGES.find((l) => l.code === normalizeLang(tag))?.native;
  return !native || native === name ? name : `${name} — ${native}`;
}

/** Every language with its name, in the order of the interface language. */
export function languageChoices(uiLang: UiLang = getLanguage()): { code: string; name: string }[] {
  return LANGUAGES.map(({ code }) => ({ code, name: languageName(code, uiLang) })).sort((a, b) =>
    a.name.localeCompare(b.name, uiLang),
  );
}

/** "English and Turkish", "İngilizce ve Türkçe". */
export function languageList(tags: readonly string[], uiLang: UiLang = getLanguage()): string {
  const names = tags.map((tag) => languageName(tag, uiLang));
  return new Intl.ListFormat(uiLang, { type: 'conjunction' }).format(names);
}

/** The language's name in `uiLang`, from the browser's own locale data. */
function nameIn(uiLang: UiLang, code: string): string | null {
  try {
    const name = new Intl.DisplayNames([uiLang], { type: 'language' }).of(code);
    if (!name || name === code) return null;
    // Intl lower-cases some names ("almanca"); a list label starts upper-case.
    return name.charAt(0).toLocaleUpperCase(uiLang) + name.slice(1);
  } catch {
    return null;
  }
}
