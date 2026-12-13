/**
 * The interface language (ADR-0009): English and Turkish.
 *
 * The core localizes the text it produces (errors, the tray); this file holds
 * the webview's own strings. The language arrives with the window — the core
 * injects `window.__OTR_I18N__` before any page script runs — so the first
 * paint is already in the right language.
 *
 * `tr` is typed against `en`: a key missing from either does not compile.
 */

export type UiLang = 'en' | 'tr';
export type UiLanguageSetting = 'system' | UiLang;

declare global {
  interface Window {
    __OTR_I18N__?: { lang: string; system: string };
  }
}

const en = {
  // Settings — groups and fields
  'settings.loading': 'Loading settings…',
  'group.language': 'Language',
  'group.capture': 'Capture',
  'group.translation': 'Translation',
  'group.general': 'General',
  'group.appearance': 'Appearance',
  'group.about': 'About',
  'field.target': 'Translate into',
  'field.source': 'Text on screen is in',
  'field.display': 'Show the translation',
  'field.service': 'Service',
  'field.autostart': 'Start with Windows',
  'field.theme': 'Theme',
  'field.uiLanguage': 'Interface language',
  'field.shortcut': 'Shortcut',
  'field.email': 'Your email (optional)',
  'field.server': 'Server',
  'field.endpoint': 'Endpoint',
  'field.model': 'Model',
  'field.textSize': 'Text size',
  'field.ocr': 'Text recognition',
  'field.connection': 'Connection',
  'hint.textSize': 'The translation, on screen and in the panel',
  'hint.shortcut': 'Click it, then press the new keys',
  'hint.autostart': 'Waits in the tray, ready for the shortcut',
  'hint.connection': 'Sends a fixed sample — never what is on screen',
  'textSize.option': '{pct}%',
  'textSize.normal': '{pct}% (normal)',
  'lang.auto': 'Detect automatically',
  'ocr.canRead': 'Windows can read {list}',
  'ocr.none': 'No text-recognition language is installed',
  'ocr.add': 'Add a language',
  'display.both': 'On the text, and in a panel',
  'display.overlay': 'On the text only',
  'display.panel': 'In a panel only',
  'provider.mymemory': 'MyMemory — free, no key',
  'provider.deepl': 'DeepL — your API key',
  'provider.google': 'Google Cloud — your API key',
  'provider.libretranslate': 'LibreTranslate — your server',
  'provider.llm': 'AI model — OpenAI-compatible',
  'theme.system': 'System',
  'theme.light': 'Light',
  'theme.dark': 'Dark',
  'uiLanguage.system': 'Follow Windows',
  'shortcut.recording': 'Press the new shortcut…',
  'mymemory.placeholder': 'raises the daily limit',
  'mymemory.note':
    'Free for about 5,000 characters a day. Adding an email raises that to 50,000; it is sent to MyMemory only.',
  'model.placeholder': 'e.g. gpt-4o-mini',
  'key.label': 'API key',
  'key.labelOptional': 'API key (if needed)',
  'key.placeholder': 'Paste your key',
  'key.placeholderSaved': '•••••••• saved',
  'key.saved': 'Key saved.',
  'key.removed': 'Key removed.',
  'key.remove': 'Remove saved key',
  'keyPage.deepl': 'Get a free DeepL API key',
  'keyPage.google': 'Get a Google Cloud key',
  'keyPage.libretranslate': 'Get a LibreTranslate key',
  'test.button': 'Test connection',
  'test.running': 'Testing…',

  // Settings — how to use, about
  'howto.title': 'How to use',
  'howto.step1.before': 'Press ',
  'howto.step1.after': ' anywhere — or click the tray icon.',
  'howto.step2': 'Drag a box around the text you want to read.',
  'howto.step3.before': 'The translation appears on top of it. Press ',
  'howto.step3.after': ' to close.',
  'howto.tray':
    "This window can be closed or minimized — the app keeps running in the tray. Find it again from the tray icon (click ^ next to the clock if it's hidden).",
  'about.text':
    'Free and open source (MIT). No account, no ads, no tracking. The screen image never leaves this computer; only the recognized text is sent, and only to the service chosen above.',
  'about.version': 'Version {version}',
  'about.source': 'Source code',
  'about.quit': 'Quit',
  'update.label': 'Updates',
  'update.hint': 'Checks GitHub only when you press the button',
  'update.check': 'Check for updates',
  'update.checking': 'Checking…',
  'update.upToDate': 'You have the latest version ({version})',
  'update.available': 'Version {version} is available',
  'update.install': 'Update now',
  'update.installing': 'Downloading {version} — the app will restart…',
  'update.manual': 'Download it from GitHub',
  'about.tray':
    'Closing or minimizing this window keeps the app running in the tray, ready for the shortcut.',

  // Panel
  'panel.translation': 'Translation',
  'panel.original': 'Original',
  'panel.detected': 'Detected',
  'panel.close': 'Close',
  'panel.closeEsc': 'Close (Esc)',
  'panel.waiting': 'Waiting for a capture…',
  'panel.translateTo': 'Translate to',
  'panel.copy': 'Copy',
  'panel.copied': 'Copied',
  'panel.smaller': 'Smaller text',
  'panel.larger': 'Larger text',
  'result.alreadyIn': 'This text is already in {language}.',

  // Overlay
  'overlay.reading': 'Reading…',
  'overlay.translating': 'Translating…',
  'overlay.readFootnote': 'The text was read — you can copy it from the panel.',
  'overlay.inPanel': 'The translation is in the panel.',
  'overlay.hintFirst': 'Drag around the text · Esc to cancel',
  'overlay.hintAgain': 'Drag again to translate more · + / − text size · Esc to close',
} as const;

export type MessageKey = keyof typeof en;

const tr: Record<MessageKey, string> = {
  'settings.loading': 'Ayarlar yükleniyor…',
  'group.language': 'Dil',
  'group.capture': 'Yakalama',
  'group.translation': 'Çeviri',
  'group.general': 'Genel',
  'group.appearance': 'Görünüm',
  'group.about': 'Hakkında',
  'field.target': 'Şu dile çevir',
  'field.source': 'Ekrandaki yazının dili',
  'field.display': 'Çeviriyi göster',
  'field.service': 'Servis',
  'field.autostart': 'Windows ile başlat',
  'field.theme': 'Tema',
  'field.uiLanguage': 'Arayüz dili',
  'field.shortcut': 'Kısayol',
  'field.email': 'E-postanız (isteğe bağlı)',
  'field.server': 'Sunucu',
  'field.endpoint': 'Adres',
  'field.model': 'Model',
  'field.textSize': 'Yazı boyutu',
  'field.ocr': 'Metin tanıma',
  'field.connection': 'Bağlantı',
  'hint.textSize': 'Ekrandaki ve paneldeki çeviri',
  'hint.shortcut': 'Tıklayın, sonra yeni tuşlara basın',
  'hint.autostart': 'Simgelerde, kısayol için hazır bekler',
  'hint.connection': 'Sabit bir örnek gönderir — ekrandakini asla',
  'textSize.option': '%{pct}',
  'textSize.normal': '%{pct} (normal)',
  'lang.auto': 'Otomatik algıla',
  'ocr.canRead': 'Windows şu dilleri okuyabilir: {list}',
  'ocr.none': 'Yüklü bir metin tanıma dili yok',
  'ocr.add': 'Dil ekle',
  'display.both': 'Yazının üstünde ve bir panelde',
  'display.overlay': 'Yalnızca yazının üstünde',
  'display.panel': 'Yalnızca bir panelde',
  'provider.mymemory': 'MyMemory — ücretsiz, anahtarsız',
  'provider.deepl': 'DeepL — kendi API anahtarınız',
  'provider.google': 'Google Cloud — kendi API anahtarınız',
  'provider.libretranslate': 'LibreTranslate — kendi sunucunuz',
  'provider.llm': 'Yapay zeka modeli — OpenAI uyumlu',
  'theme.system': 'Sistem',
  'theme.light': 'Açık',
  'theme.dark': 'Koyu',
  'uiLanguage.system': "Windows'u izle",
  'shortcut.recording': 'Yeni kısayola basın…',
  'mymemory.placeholder': 'günlük sınırı artırır',
  'mymemory.note':
    "Günde yaklaşık 5.000 karaktere kadar ücretsiz. E-posta eklemek bunu 50.000'e çıkarır; e-posta yalnızca MyMemory'ye gönderilir.",
  'model.placeholder': 'örn. gpt-4o-mini',
  'key.label': 'API anahtarı',
  'key.labelOptional': 'API anahtarı (gerekirse)',
  'key.placeholder': 'Anahtarınızı yapıştırın',
  'key.placeholderSaved': '•••••••• kayıtlı',
  'key.saved': 'Anahtar kaydedildi.',
  'key.removed': 'Anahtar silindi.',
  'key.remove': 'Kayıtlı anahtarı sil',
  'keyPage.deepl': 'Ücretsiz DeepL API anahtarı al',
  'keyPage.google': 'Google Cloud anahtarı al',
  'keyPage.libretranslate': 'LibreTranslate anahtarı al',
  'test.button': 'Bağlantıyı test et',
  'test.running': 'Test ediliyor…',

  'howto.title': 'Nasıl kullanılır',
  'howto.step1.before': 'Herhangi bir yerde ',
  'howto.step1.after': ' tuşlarına basın — ya da simgeye tıklayın.',
  'howto.step2': 'Okumak istediğiniz yazının çevresine bir kutu çizin.',
  'howto.step3.before': 'Çeviri yazının üstünde belirir. Kapatmak için ',
  'howto.step3.after': ' tuşuna basın.',
  'howto.tray':
    'Bu pencere kapatılabilir ya da simge durumuna küçültülebilir — uygulama saatin yanındaki simgelerde çalışmaya devam eder. Tekrar açmak için oradaki simgeye sağ tıklayın (gizliyse saatin yanındaki ^ işaretine tıklayın).',
  'about.text':
    'Ücretsiz ve açık kaynak (MIT). Hesap yok, reklam yok, takip yok. Ekran görüntüsü bu bilgisayardan hiç çıkmaz; yalnızca tanınan yazı, yalnızca yukarıda seçilen servise gönderilir.',
  'about.version': 'Sürüm {version}',
  'about.source': 'Kaynak kod',
  'about.quit': 'Çıkış',
  'update.label': 'Güncellemeler',
  'update.hint': "GitHub'a yalnızca düğmeye bastığınızda bakar",
  'update.check': 'Güncellemeleri denetle',
  'update.checking': 'Denetleniyor…',
  'update.upToDate': 'En son sürümü kullanıyorsunuz ({version})',
  'update.available': 'Sürüm {version} hazır',
  'update.install': 'Şimdi güncelle',
  'update.installing': '{version} indiriliyor — uygulama yeniden başlayacak…',
  'update.manual': "GitHub'dan indirin",
  'about.tray':
    'Bu pencereyi kapatmak ya da küçültmek uygulamayı kapatmaz; uygulama simgelerde, kısayol için hazır bekler.',

  'panel.translation': 'Çeviri',
  'panel.original': 'Orijinal',
  'panel.detected': 'Algılanan',
  'panel.close': 'Kapat',
  'panel.closeEsc': 'Kapat (Esc)',
  'panel.waiting': 'Yakalama bekleniyor…',
  'panel.translateTo': 'Şu dile çevir',
  'panel.copy': 'Kopyala',
  'panel.copied': 'Kopyalandı',
  'panel.smaller': 'Yazıyı küçült',
  'panel.larger': 'Yazıyı büyüt',
  'result.alreadyIn': 'Bu yazı zaten {language}.',

  'overlay.reading': 'Okunuyor…',
  'overlay.translating': 'Çevriliyor…',
  'overlay.readFootnote': 'Yazı okundu — panelden kopyalayabilirsiniz.',
  'overlay.inPanel': 'Çeviri panelde.',
  'overlay.hintFirst': 'Yazının çevresine kutu çizin · Esc ile iptal',
  'overlay.hintAgain': 'Daha fazlası için tekrar çizin · + / − yazı boyutu · Esc ile kapat',
};

export const MESSAGES: Record<UiLang, Record<MessageKey, string>> = { en, tr };

function asUiLang(tag: string | undefined): UiLang | null {
  const primary = (tag ?? '').trim().toLowerCase().split(/[-_]/)[0];
  return primary === 'en' || primary === 'tr' ? primary : null;
}

/** The stored setting against Windows' display language; English otherwise. */
export function resolveUiLanguage(setting: string, system: string): UiLang {
  if (setting === 'en' || setting === 'tr') return setting;
  return asUiLang(system) ?? 'en';
}

/** What the core told this window when it created it. */
export function windowLanguage(): { lang: UiLang; system: UiLang } {
  const injected = typeof window === 'undefined' ? undefined : window.__OTR_I18N__;
  const fallback =
    asUiLang(typeof navigator === 'undefined' ? undefined : navigator.language) ?? 'en';
  return {
    lang: asUiLang(injected?.lang) ?? fallback,
    system: asUiLang(injected?.system) ?? fallback,
  };
}

let current: UiLang = windowLanguage().lang;

export function getLanguage(): UiLang {
  return current;
}

export function setLanguage(lang: UiLang): void {
  current = lang;
  if (typeof document !== 'undefined') document.documentElement.lang = lang;
}

/** The message for `key`, with `{name}` placeholders filled from `params`. */
export function t(key: MessageKey, params: Record<string, string | number> = {}): string {
  const template = MESSAGES[current][key];
  return template.replace(/\{(\w+)\}/g, (whole, name: string) =>
    name in params ? String(params[name]) : whole,
  );
}
