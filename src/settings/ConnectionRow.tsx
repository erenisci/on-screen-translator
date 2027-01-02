import { useState } from 'react';
import { announce } from '../lib/announce';
import { t } from '../lib/i18n';
import { testProvider, toAppError } from '../lib/ipc';
import type { ProviderHealth, ProviderId } from '../lib/types';
import { written } from '../lib/useSettings';
import { Button } from '../ui/Button';
import { Good } from './Good';
import { Row } from './Row';

/** A real question to the service with a fixed sentence, never what is on the screen (FR-63). */
export function ConnectionRow({ provider }: { provider: ProviderId }) {
  const [testing, setTesting] = useState(false);
  const [health, setHealth] = useState<ProviderHealth | null>(null);

  const test = () => {
    setTesting(true);
    setHealth(null);
    // After the address or key that was typed a moment ago is stored.
    written()
      .then(() => testProvider(provider))
      .catch((thrown: unknown) => ({ ok: false, message: toAppError(thrown).message }))
      .then((answer) => {
        setTesting(false);
        setHealth(answer);
        announce(answer.message);
      });
  };

  return (
    <Row
      label={t('field.connection')}
      labelsControl={false}
      faulty={health?.ok === false}
      hint={health?.ok ? <Good>{health.message}</Good> : (health?.message ?? t('hint.connection'))}
    >
      {(names) => (
        <Button {...names} off={testing} onClick={test}>
          {testing ? t('test.running') : t('test.button')}
        </Button>
      )}
    </Row>
  );
}
