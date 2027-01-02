import { isUnencrypted } from '../lib/address';
import { useEffect, useState } from 'react';
import { t } from '../lib/i18n';
import { getProviderStatus, listOcrLanguages, openExternal } from '../lib/ipc';
import { languageList } from '../lib/languages';
import type { ProviderId, ProviderStatus, Settings } from '../lib/types';
import { written, type SettingsHandle } from '../lib/useSettings';
import { Button } from '../ui/Button';
import { LanguageSelect } from '../ui/LanguageSelect';
import { Select } from '../ui/Select';
import { TextField } from '../ui/TextField';
import { ConnectionRow } from './ConnectionRow';
import { KeyRow } from './KeyRow';
import { Row } from './Row';

export function Translation({ settings, handle }: { settings: Settings; handle: SettingsHandle }) {
  const { change } = handle;
  const { provider } = settings;
  const { status, askAgain } = useProviderStatus(settings);
  // Only an address is called wrong here. A key that is not there yet is no
  // fault while somebody is setting the service up.
  const addressFault = status?.problem?.code === 'PROVIDER_ADDRESS' ? status.problem.message : null;

  const addressHint = (address: string | null, usual: string) =>
    addressFault ?? (isUnencrypted(address) ? t('hint.unencrypted') : usual);

  const services: { value: ProviderId; label: string }[] = [
    { value: 'mymemory', label: t('provider.mymemory') },
    { value: 'deepl', label: t('provider.deepl') },
    { value: 'google', label: t('provider.google') },
    { value: 'libretranslate', label: t('provider.libretranslate') },
    { value: 'llm', label: t('provider.llm') },
  ];
  // A typing error in the file, or a newer version wrote it. Nothing is sent
  // until one is chosen.
  const isKnown = services.some(({ value }) => value === provider);

  return (
    <>
      <Row label={t('field.service')}>
        {(names) => (
          <Select
            {...names}
            value={provider}
            onChange={(next) => change({ provider: next as ProviderId })}
            choices={
              isKnown ? services : [{ value: provider, label: t('service.choose') }, ...services]
            }
          />
        )}
      </Row>

      {provider === 'mymemory' ? (
        <Row label={t('field.email')} hint={t('mymemory.note')}>
          {(names) => (
            <TextField
              {...names}
              type="email"
              value={settings.mymemoryEmail}
              onDone={(mymemoryEmail) => change({ mymemoryEmail })}
              placeholder={t('mymemory.placeholder')}
            />
          )}
        </Row>
      ) : null}

      {provider === 'libretranslate' ? (
        <Row
          label={t('field.server')}
          hint={addressHint(settings.libretranslateEndpoint, t('hint.server'))}
          faulty={addressFault !== null}
        >
          {(names) => (
            <TextField
              {...names}
              type="url"
              value={settings.libretranslateEndpoint}
              onDone={(libretranslateEndpoint) => change({ libretranslateEndpoint })}
              placeholder="https://libretranslate.com"
              faulty={addressFault !== null}
            />
          )}
        </Row>
      ) : null}

      {provider === 'llm' ? (
        <>
          <Row
            label={t('field.endpoint')}
            hint={addressHint(settings.llmEndpoint, t('hint.endpoint'))}
            faulty={addressFault !== null}
          >
            {(names) => (
              <TextField
                {...names}
                type="url"
                value={settings.llmEndpoint}
                onDone={(llmEndpoint) => change({ llmEndpoint })}
                placeholder="https://api.openai.com/v1"
                faulty={addressFault !== null}
              />
            )}
          </Row>
          <Row label={t('field.model')}>
            {(names) => (
              <TextField
                {...names}
                value={settings.llmModel}
                onDone={(llmModel) => change({ llmModel })}
                placeholder={t('model.placeholder')}
              />
            )}
          </Row>
        </>
      ) : null}

      {isKnown && provider !== 'mymemory' ? (
        <>
          <KeyRow key={`key-${provider}`} provider={provider} status={status} onSaved={askAgain} />
          <ConnectionRow key={`connection-${provider}`} provider={provider} />
        </>
      ) : null}

      <Row label={t('field.source')}>
        {(names) => (
          <LanguageSelect
            {...names}
            allowAuto
            value={settings.sourceLanguage}
            onChange={(sourceLanguage) => change({ sourceLanguage })}
          />
        )}
      </Row>
      <ReadableRow />
    </>
  );
}

/** What Windows can read, said here and not only when a capture has failed (FR-34). */
function ReadableRow() {
  const [languages, setLanguages] = useState<string[] | null>(null);

  useEffect(() => {
    const ask = () => {
      listOcrLanguages()
        .then(setLanguages)
        .catch(() => undefined);
    };
    ask();
    // Back from the settings of Windows, where a language may have been added.
    window.addEventListener('focus', ask);
    return () => window.removeEventListener('focus', ask);
  }, []);

  const hint =
    languages === null
      ? undefined
      : languages.length > 0
        ? t('ocr.canRead', { list: languageList(languages) })
        : t('ocr.none');

  return (
    <Row label={t('field.ocr')} hint={hint} labelsControl={false}>
      {(names) => (
        <Button
          {...names}
          onClick={() => void openExternal('ms-settings:regionlanguage').catch(() => undefined)}
        >
          {t('ocr.add')}
        </Button>
      )}
    </Row>
  );
}

/** How the chosen service stands. Asked again when what it depends on is stored. */
function useProviderStatus({ provider, libretranslateEndpoint, llmEndpoint, llmModel }: Settings) {
  const [answer, setAnswer] = useState<{ provider: ProviderId; status: ProviderStatus } | null>(
    null,
  );
  const [asked, setAsked] = useState(0);

  useEffect(() => {
    let gone = false;
    written()
      .then(() => getProviderStatus(provider))
      .then((status) => {
        if (!gone) setAnswer({ provider, status });
      })
      .catch(() => undefined);
    return () => {
      gone = true;
    };
  }, [provider, libretranslateEndpoint, llmEndpoint, llmModel, asked]);

  return {
    // Never the answer of the service chosen before.
    status: answer?.provider === provider ? answer.status : null,
    askAgain: () => setAsked((count) => count + 1),
  };
}
