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
  'group.translation': 'Translation',
  'group.general': 'General',
  'group.about': 'About',
  'field.target': 'Translate into',
  'field.source': 'Text on screen is in',
  'field.display': 'Show translation',
  'field.service': 'Service',
  'field.autostart': 'Start with Windows',
  'field.theme': 'Theme',
  'field.uiLanguage': 'App language',
  'field.shortcut': 'Shortcut',
  'field.email': 'Your email (optional)',
  'field.server': 'Server address',
  'field.endpoint': 'Server address',
  'field.model': 'Model',
  'field.textSize': 'Text size',
  'field.ocr': 'Readable languages',
  'field.connection': 'Connection',
  'hint.textSize': 'On the screen and in the panel',
  'hint.shortcut': 'Click it, then press the new keys',
  'hint.autostart': 'Waits beside the clock',
  'hint.connection': 'Sends a fixed sentence, nothing from your screen',
  'textSize.option': '{pct}%',
  'textSize.normal': '{pct}% (normal)',
  'lang.auto': 'Detect automatically',
  'ocr.canRead': 'Windows can read {list}',
  'ocr.none': 'Windows has no language for reading yet',
  'ocr.add': 'Add a language',
  'display.both': 'On the text and in a panel',
  'display.overlay': 'On the text only',
  'display.panel': 'In a panel only',
  'provider.mymemory': 'MyMemory, free, no key',
  'provider.deepl': 'DeepL, with your key',
  'provider.google': 'Google Translate, with your key',
  'provider.libretranslate': 'LibreTranslate, your server',
  'provider.llm': 'AI model',
  'theme.system': 'System',
  'theme.light': 'Light',
  'theme.dark': 'Dark',
  'uiLanguage.system': 'Same as Windows',
  'shortcut.recording': 'Press the new keys…',
  'mymemory.placeholder': 'name@example.com',
  'mymemory.note': '5,000 characters a day, 50,000 with an email. Only MyMemory gets it.',
  'model.placeholder': 'e.g. gpt-4o-mini',
  'key.label': 'API key',
  'key.labelOptional': 'API key (if needed)',
  'key.placeholder': 'Paste your key',
  'key.placeholderSaved': '•••••••• saved',
  'key.saved': 'Key saved.',
  'key.removed': 'Key removed.',
  'key.remove': 'Remove saved key',
  'keyPage.deepl': 'Get a free DeepL key',
  'keyPage.google': 'Get a Google key',
  'keyPage.libretranslate': 'Get a LibreTranslate key',
  'test.button': 'Test connection',
  'test.running': 'Testing…',

  // Settings — how to use, about
  'about.version': 'Version {version}',
  'about.source': 'Source code',
  'about.quit': 'Quit',
  'update.hint': 'Asks GitHub only when you press the button',
  'update.check': 'Check for updates',
  'update.checking': 'Checking…',
  'update.upToDate': 'You have the latest version',
  'update.available': 'Version {version} is available',
  'update.install': 'Update now',
  'update.installing': 'Downloading {version}. The app will close and open again by itself.',
  'update.manual': 'Download from GitHub',

  // Panel
  'panel.translation': 'Translation',
  'panel.original': 'Original',
  'panel.close': 'Close',
  'panel.waiting': 'No translation yet',
  'panel.copy': 'Copy',
  'panel.copied': 'Copied',
  'panel.smaller': 'Smaller text',
  'panel.larger': 'Larger text',
  'result.alreadyIn': 'This text is already in {language}.',

  // Overlay
  'overlay.reading': 'Reading…',
  'overlay.translating': 'Translating…',
  'overlay.inPanel': 'The translation is in the panel.',

  // 1.1, Settings: notices above the places, General
  'settings.places': 'Settings',
  'notice.changeShortcut': 'Change shortcut',
  'shortcut.recordingHint': '{esc} keeps the old ones',
  'shortcut.needsModifier': 'Other apps need {keys}. Add Ctrl, Alt or Win.',
  'shortcut.unusableKey': 'This key cannot be used. Try a letter, a number or an F key.',
  'shortcut.name': 'Shortcut: {keys}. Press to change it.',
  'shortcut.changed': 'The shortcut is now {keys}',
  'keyName.space': 'Space',

  // 1.1, Settings: Translation
  'hint.server': 'Empty means libretranslate.com, which needs a key',
  'hint.endpoint': 'OpenAI-compatible, also Ollama on this computer',
  'hint.unencrypted': 'Not encrypted: others on your network can read the text and the key.',
  'service.choose': 'Choose a service',
  'key.hint': 'Kept in Windows Credential Manager',
  'key.otherAddress': 'The saved key is only for {address}',
  'key.otherAddressUnknown':
    'Enter the key again. It is not known which server the saved one is for.',
  'key.removeShort': 'Remove',
  'key.removeConfirm': 'Remove the key?',

  // 1.1, Settings: About
  'about.howto': 'How to use',
  'about.howtoHint': 'Shows the first page again',
  'about.logs': 'Log folder',
  'about.logsHint': 'Helps when you report a fault. What you read is never in it.',
  'about.quitHint': 'The shortcut stops working too',
  'about.open': 'Open',
  'about.openNamed': 'Open: {what}',
  'about.license': 'Free and open source, MIT license.',
  'update.updating': 'Updating…',

  // The three privacy sentences. README and release notes use them word for word (docs/content.md).
  'privacy.picture': 'The picture of your screen never leaves this computer.',
  'privacy.text':
    'From your screen, only the text in your box is sent, and only to the translation service set in Settings.',
  'privacy.noTracking': 'No account, no ads, no tracking.',

  // 1.1, first start and "How to use". Under it stands one of TRY_SENTENCES.
  'start.title': 'Read the text on your screen in your language',
  'start.try': 'Try it here',
  'start.tryKeys': 'Press {keys}, then drag a box around this sentence.',
  'start.autostartHint': 'Waits beside the clock. Hidden? Click ^ there.',
  'start.textSent':
    'The text in your box goes to {service} to be translated, so leave out passwords.',
  'start.textSentModel': 'The text in your box goes to the AI model set in Settings.',
  'start.googleName': 'Google Translate',
  'start.allSettings': 'All settings',
  'start.done': 'Done',

  // 1.1, one button for each fault, in panel, overlay and notices
  'action.tryAgain': 'Try again',
  'action.openSettings': 'Open Settings',
  'action.openLanguageSettings': 'Open Windows language settings',

  // 1.1, panel
  'panel.unknownSource': 'Unknown language',
  'panel.sourceName': 'Original language: {language}',
  'panel.keepOpen': 'Keep open',
  'panel.keepOpenTip': 'Stays after Esc and shows the next translation too',
  'panel.closeTip': 'Close the panel',
  'panel.copyTranslation': 'Copy translation',
  'panel.copyTranslationTip': 'Copy translation (Ctrl+C)',
  'panel.copyOriginal': 'Copy original',
  'panel.copyOriginalTip': 'Copy original (Ctrl+Shift+C)',
  'panel.smallerTip': 'Smaller text (−)',
  'panel.largerTip': 'Larger text (+)',
  'panel.changeFailed': 'Could not translate into {language}.',
  'panel.earlierKept': 'The earlier translation is still here.',

  // 1.1, overlay: hints, notes, result bar. {esc} and the other keys are drawn as keys: split().
  'overlay.name': 'Choose text on the screen',
  'overlay.hint.draw': 'Drag a box around the text · {esc} to cancel',
  'overlay.hint.drawOrRepeat':
    'Drag a box around the text · {enter} for the same area · {esc} to cancel',
  'overlay.hint.result':
    'Drag again for more · {copy} to copy · {larger} {smaller} text size · {esc} to close',
  'overlay.cancel': '{esc} to cancel',
  'overlay.otherLanguage': 'You can choose another language in the panel.',
  'bar.name': 'Translation',
  'bar.showPanel': 'Show panel',

  // 1.1, only for the screen reader
  'announce.translation': 'Translation: {text}',
  'announce.copiedTranslation': 'Translation copied',
  'announce.copiedOriginal': 'Original copied',
  'announce.textSize': 'Text size {pct}%',

  // When the core could not even answer (toAppError in ipc.ts)
  'error.unexpected': 'Something went wrong in the app.',
  'error.unexpectedAction': 'Try again. If it keeps happening, quit the app and start it again.',
} as const;

export type MessageKey = keyof typeof en;

const tr: Record<MessageKey, string> = {
  'settings.loading': 'Ayarlar yükleniyor…',
  'group.translation': 'Çeviri',
  'group.general': 'Genel',
  'group.about': 'Hakkında',
  'field.target': 'Çeviri dili',
  'field.source': 'Ekrandaki yazının dili',
  'field.display': 'Çevirinin yeri',
  'field.service': 'Servis',
  'field.autostart': 'Windows ile başlat',
  'field.theme': 'Tema',
  'field.uiLanguage': 'Uygulama dili',
  'field.shortcut': 'Kısayol',
  'field.email': 'E-postanız (isteğe bağlı)',
  'field.server': 'Sunucu adresi',
  'field.endpoint': 'Sunucu adresi',
  'field.model': 'Model',
  'field.textSize': 'Yazı boyutu',
  'field.ocr': 'Okunabilen diller',
  'field.connection': 'Bağlantı',
  'hint.textSize': 'Ekranda ve panelde',
  'hint.shortcut': 'Tıklayın, sonra yeni tuşlara basın',
  'hint.autostart': 'Saatin yanında bekler',
  'hint.connection': 'Hazır bir cümle gönderir, ekranınızdan bir şey göndermez',
  'textSize.option': '%{pct}',
  'textSize.normal': '%{pct} (normal)',
  'lang.auto': 'Otomatik algıla',
  'ocr.canRead': "Windows'un okuyabildikleri: {list}",
  'ocr.none': "Windows'ta okuma için yüklü dil yok",
  'ocr.add': 'Dil ekle',
  'display.both': 'Yazının üstünde ve panelde',
  'display.overlay': 'Yalnızca yazının üstünde',
  'display.panel': 'Yalnızca panelde',
  'provider.mymemory': 'MyMemory, ücretsiz, anahtarsız',
  'provider.deepl': 'DeepL, kendi anahtarınızla',
  'provider.google': 'Google Çeviri, anahtarınızla',
  'provider.libretranslate': 'LibreTranslate, sunucunuz',
  'provider.llm': 'Yapay zekâ modeli',
  'theme.system': 'Sistem',
  'theme.light': 'Açık',
  'theme.dark': 'Koyu',
  'uiLanguage.system': 'Windows ile aynı',
  'shortcut.recording': 'Yeni tuşlara basın…',
  'mymemory.placeholder': 'ad@example.com',
  'mymemory.note': "Günde 5.000 karakter, e-postayla 50.000. Yalnızca MyMemory'ye gider.",
  'model.placeholder': 'örn. gpt-4o-mini',
  'key.label': 'API anahtarı',
  'key.labelOptional': 'API anahtarı (gerekirse)',
  'key.placeholder': 'Anahtarı yapıştırın',
  'key.placeholderSaved': '•••••••• kayıtlı',
  'key.saved': 'Anahtar kaydedildi.',
  'key.removed': 'Anahtar silindi.',
  'key.remove': 'Kayıtlı anahtarı sil',
  'keyPage.deepl': 'Ücretsiz DeepL anahtarı al',
  'keyPage.google': 'Google anahtarı al',
  'keyPage.libretranslate': 'LibreTranslate anahtarı al',
  'test.button': 'Bağlantıyı test et',
  'test.running': 'Test ediliyor…',

  'about.version': 'Sürüm {version}',
  'about.source': 'Kaynak kod',
  'about.quit': 'Çıkış',
  'update.hint': "GitHub'a yalnızca düğmeye basınca sorar",
  'update.check': 'Güncellemeleri denetle',
  'update.checking': 'Denetleniyor…',
  'update.upToDate': 'En son sürümü kullanıyorsunuz',
  'update.available': '{version} sürümü çıktı',
  'update.install': 'Şimdi güncelle',
  'update.installing': '{version} indiriliyor. Uygulama kendiliğinden kapanıp yeniden açılacak.',
  'update.manual': "GitHub'dan indir",

  'panel.translation': 'Çeviri',
  'panel.original': 'Orijinal',
  'panel.close': 'Kapat',
  'panel.waiting': 'Henüz çeviri yok',
  'panel.copy': 'Kopyala',
  'panel.copied': 'Kopyalandı',
  'panel.smaller': 'Yazıyı küçült',
  'panel.larger': 'Yazıyı büyüt',
  'result.alreadyIn': 'Bu yazı zaten {language}.',

  'overlay.reading': 'Okunuyor…',
  'overlay.translating': 'Çevriliyor…',
  'overlay.inPanel': 'Çeviri panelde.',

  'settings.places': 'Ayarlar',
  'notice.changeShortcut': 'Kısayolu değiştir',
  'shortcut.recordingHint': 'Vazgeçmek için {esc}',
  'shortcut.needsModifier': '{keys} tek başına olmaz. Ctrl, Alt ya da Win ekleyin.',
  'shortcut.unusableKey': 'Bu tuş kullanılamıyor. Bir harf, rakam ya da F tuşu deneyin.',
  'shortcut.name': 'Kısayol: {keys}. Değiştirmek için basın.',
  'shortcut.changed': 'Yeni kısayol: {keys}',
  'keyName.space': 'Boşluk',

  'hint.server': 'Boşsa libretranslate.com kullanılır, o da anahtar ister',
  'hint.endpoint': 'OpenAI uyumlu; bu bilgisayardaki Ollama da olur',
  'hint.unencrypted': 'Şifreli değil: ağınızdaki başkaları yazıyı ve anahtarı okuyabilir.',
  'service.choose': 'Servis seçin',
  'key.hint': "Windows Kimlik Bilgileri Yöneticisi'nde saklanır",
  'key.otherAddress': 'Kayıtlı anahtar yalnızca {address} için',
  'key.otherAddressUnknown':
    'Anahtarı yeniden girin. Kayıtlı olanın hangi sunucuya ait olduğu bilinmiyor.',
  'key.removeShort': 'Sil',
  'key.removeConfirm': 'Anahtar silinsin mi?',

  'about.howto': 'Nasıl kullanılır',
  'about.howtoHint': 'İlk sayfayı yeniden açar',
  'about.logs': 'Günlük klasörü',
  'about.logsHint': 'Sorun bildirirken işe yarar. Okuduklarınız yazılmaz.',
  'about.quitHint': 'Kısayol da artık çalışmaz',
  'about.open': 'Aç',
  'about.openNamed': 'Aç: {what}',
  'about.license': 'Ücretsiz ve açık kaynak, MIT lisansı.',
  'update.updating': 'Güncelleniyor…',

  'privacy.picture': 'Ekran görüntüsü bu bilgisayardan hiç çıkmaz.',
  'privacy.text':
    "Ekranınızdan yalnızca çizdiğiniz kutudaki yazı gönderilir, o da yalnızca Ayarlar'da seçili çeviri servisine.",
  'privacy.noTracking': 'Hesap yok, reklam yok, takip yok.',

  'start.title': 'Ekrandaki yazıları kendi dilinizde okuyun',
  'start.try': 'Burada deneyin',
  'start.tryKeys': '{keys} tuşlarına basın, sonra bu cümlenin çevresine bir kutu çizin.',
  'start.autostartHint': 'Saatin yanında bekler. Görünmüyorsa oradaki ^ işaretine tıklayın.',
  'start.textSent':
    'Kutudaki yazı çevrilmek üzere {service} servisine gider; parolaları kutuya almayın.',
  'start.textSentModel': "Kutudaki yazı Ayarlar'da seçili yapay zekâ modeline gider.",
  'start.googleName': 'Google Çeviri',
  'start.allSettings': 'Tüm ayarlar',
  'start.done': 'Bitti',

  'action.tryAgain': 'Yeniden dene',
  'action.openSettings': 'Ayarları aç',
  'action.openLanguageSettings': 'Windows dil ayarlarını aç',

  'panel.unknownSource': 'Bilinmeyen dil',
  'panel.sourceName': 'Orijinalin dili: {language}',
  'panel.keepOpen': 'Açık tut',
  'panel.keepOpenTip': "Esc'ten sonra da kalır, sonraki çeviriyi de gösterir",
  'panel.closeTip': 'Paneli kapat',
  'panel.copyTranslation': 'Çeviriyi kopyala',
  'panel.copyTranslationTip': 'Çeviriyi kopyala (Ctrl+C)',
  'panel.copyOriginal': 'Orijinali kopyala',
  'panel.copyOriginalTip': 'Orijinali kopyala (Ctrl+Shift+C)',
  'panel.smallerTip': 'Yazıyı küçült (−)',
  'panel.largerTip': 'Yazıyı büyüt (+)',
  'panel.changeFailed': '{language} çeviri yapılamadı.',
  'panel.earlierKept': 'Önceki çeviri aşağıda duruyor.',

  'overlay.name': 'Ekrandan yazı seçin',
  'overlay.hint.draw': 'Yazının çevresine bir kutu çizin · Vazgeçmek için {esc}',
  'overlay.hint.drawOrRepeat':
    'Yazının çevresine bir kutu çizin · Aynı alan için {enter} · Vazgeçmek için {esc}',
  'overlay.hint.result':
    'Başka yazı için yeniden çizin · Kopyalamak için {copy} · Yazı boyutu {larger} {smaller} · Kapatmak için {esc}',
  'overlay.cancel': 'Vazgeçmek için {esc}',
  'overlay.otherLanguage': 'Panelden başka bir dil seçebilirsiniz.',
  'bar.name': 'Çeviri',
  'bar.showPanel': 'Paneli göster',

  'announce.translation': 'Çeviri: {text}',
  'announce.copiedTranslation': 'Çeviri kopyalandı',
  'announce.copiedOriginal': 'Orijinal kopyalandı',
  'announce.textSize': 'Yazı boyutu %{pct}',

  'error.unexpected': 'Uygulamada bir sorun oluştu.',
  'error.unexpectedAction': 'Yeniden deneyin. Düzelmezse uygulamadan çıkıp yeniden açın.',
};

/**
 * The sentence to try at the first start: English, or Spanish when the target
 * is English. The same in every interface language. Chosen because `whatlang`
 * is sure of both (1.00, needed is 0.5) and MyMemory translates them well;
 * measure again before changing a word.
 */
export const TRY_SENTENCES = {
  en: 'The library is closed this morning, but it will open again at two.',
  es: 'La biblioteca está cerrada esta mañana, pero abre a las dos.',
} as const;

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

/** A piece of a message: plain text, or a placeholder the page draws itself. */
export type MessagePart = { text: string } | { slot: string };

/**
 * The message for `key` in pieces, for sentences that hold keys drawn as keys
 * ("Press {keys}, then ..."). Word order belongs to the language, so a page
 * must never glue such a sentence together from halves.
 */
export function split(key: MessageKey): MessagePart[] {
  return MESSAGES[current][key]
    .split(/(\{\w+\})/)
    .filter((piece) => piece !== '')
    .map((piece) => (/^\{\w+\}$/.test(piece) ? { slot: piece.slice(1, -1) } : { text: piece }));
}
