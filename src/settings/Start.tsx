import { t, TRY_SENTENCES } from '../lib/i18n';
import { keyNames } from '../lib/keyNames';
import { normalizeLang } from '../lib/languages';
import type { ProviderId, Settings } from '../lib/types';
import type { SettingsHandle } from '../lib/useSettings';
import { Button } from '../ui/Button';
import { KeyCaps } from '../ui/KeyCaps';
import { LanguageSelect } from '../ui/LanguageSelect';
import { Sentence } from '../ui/Sentence';
import { AutostartRow } from './AutostartRow';
import { Row } from './Row';
import { ShortcutRow } from './ShortcutRow';
import { Title } from './Title';

interface StartProps {
  settings: Settings;
  handle: SettingsHandle;
  shortcutFault: string | null;
  focusTitle: boolean;
  onAllSettings: () => void;
  onDone: () => void;
}

/**
 * The first view, and *How to use* later. Nothing is played: the shortcut
 * captures this window like any other, and the sentence is really translated.
 */
export function Start({
  settings,
  handle,
  shortcutFault,
  focusTitle,
  onAllSettings,
  onDone,
}: StartProps) {
  const sample = normalizeLang(settings.targetLanguage) === 'en' ? 'es' : 'en';
  return (
    <main className="flex min-h-full flex-col px-12 pt-7 pb-6">
      <Title focus={focusTitle}>{t('start.title')}</Title>
      <div className="mt-1 mb-6">
        <Row label={t('field.target')}>
          {(names) => (
            <LanguageSelect
              {...names}
              value={settings.targetLanguage}
              onChange={(targetLanguage) => {
                if (targetLanguage) handle.change({ targetLanguage });
              }}
            />
          )}
        </Row>
        <section className="border-b border-line py-4">
          <h2 className="font-semibold">{t('start.try')}</h2>
          {shortcutFault ? (
            <ShortcutRow
              current={settings.hotkey}
              onChanged={(hotkey) => handle.known({ hotkey })}
              fault={shortcutFault}
              asked={0}
            />
          ) : (
            <p className="mt-0.5">
              <Sentence
                id="start.tryKeys"
                slots={{ keys: <KeyCaps keys={keyNames(settings.hotkey)} /> }}
              />
            </p>
          )}
          <p lang={sample} className="mt-3 bg-side px-6 py-5 text-[20px] leading-7 select-text">
            {TRY_SENTENCES[sample]}
          </p>
        </section>
        <AutostartRow settings={settings} handle={handle} hint={t('start.autostartHint')} />
      </div>
      <footer className="mt-auto flex items-center gap-2">
        <p className="flex-1 pr-4 text-[12px] leading-[18px] text-soft select-text">
          {t('privacy.picture')} {whereTextGoes(settings.provider)}
        </p>
        <Button onClick={onAllSettings}>{t('start.allSettings')}</Button>
        <Button kind="first" onClick={onDone}>
          {t('start.done')}
        </Button>
      </footer>
    </main>
  );
}

function whereTextGoes(provider: ProviderId): string {
  if (provider === 'llm') return t('start.textSentModel');
  const names: Record<Exclude<ProviderId, 'llm'>, string> = {
    mymemory: 'MyMemory',
    deepl: 'DeepL',
    libretranslate: 'LibreTranslate',
    google: t('start.googleName'),
  };
  // A service this version does not know gets nothing, so there is nothing to say.
  return provider in names ? t('start.textSent', { service: names[provider] }) : '';
}
