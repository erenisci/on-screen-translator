import { t } from '../lib/i18n';
import { TEXT_SCALES } from '../lib/textScale';
import type { SettingsHandle } from '../lib/useSettings';
import type { Settings } from '../lib/types';
import { ChoiceOfThree } from '../ui/ChoiceOfThree';
import { LanguageSelect } from '../ui/LanguageSelect';
import { Select } from '../ui/Select';
import { AutostartRow } from './AutostartRow';
import { Row } from './Row';
import { ShortcutRow } from './ShortcutRow';

interface GeneralProps {
  settings: Settings;
  handle: SettingsHandle;
  shortcutFault: string | null;
  shortcutAsked: number;
}

export function General({ settings, handle, shortcutFault, shortcutAsked }: GeneralProps) {
  const { change, known } = handle;
  return (
    <>
      <Row label={t('field.target')}>
        {(names) => (
          <LanguageSelect
            {...names}
            value={settings.targetLanguage}
            onChange={(targetLanguage) => {
              if (targetLanguage) change({ targetLanguage });
            }}
          />
        )}
      </Row>
      <ShortcutRow
        current={settings.hotkey}
        onChanged={(hotkey) => known({ hotkey })}
        fault={shortcutFault}
        asked={shortcutAsked}
      />
      <Row label={t('field.display')}>
        {(names) => (
          <Select
            {...names}
            value={settings.resultDisplayMode}
            onChange={(mode) =>
              change({ resultDisplayMode: mode as Settings['resultDisplayMode'] })
            }
            choices={[
              { value: 'both', label: t('display.both') },
              { value: 'overlay', label: t('display.overlay') },
              { value: 'panel', label: t('display.panel') },
            ]}
          />
        )}
      </Row>
      <Row label={t('field.textSize')} hint={t('hint.textSize')}>
        {(names) => (
          <Select
            {...names}
            value={String(settings.textScale)}
            onChange={(pct) => change({ textScale: Number(pct) })}
            choices={TEXT_SCALES.map((pct) => ({
              value: String(pct),
              label: t(pct === 100 ? 'textSize.normal' : 'textSize.option', { pct }),
            }))}
          />
        )}
      </Row>
      <Row label={t('field.theme')} labelsControl={false}>
        {({ id }) => (
          <ChoiceOfThree
            aria-labelledby={`${id}-label`}
            value={settings.theme}
            onChange={(theme) => change({ theme })}
            choices={[
              { value: 'system', label: t('theme.system') },
              { value: 'light', label: t('theme.light') },
              { value: 'dark', label: t('theme.dark') },
            ]}
          />
        )}
      </Row>
      <Row label={t('field.uiLanguage')}>
        {(names) => (
          <Select
            {...names}
            value={settings.uiLanguage}
            onChange={(language) => change({ uiLanguage: language as Settings['uiLanguage'] })}
            choices={[
              { value: 'system', label: t('uiLanguage.system') },
              // Each in its own name: whoever cannot read the current language
              // must still find theirs.
              { value: 'en', label: 'English' },
              { value: 'tr', label: 'Türkçe' },
            ]}
          />
        )}
      </Row>
      <AutostartRow settings={settings} handle={handle} hint={t('hint.autostart')} />
    </>
  );
}
