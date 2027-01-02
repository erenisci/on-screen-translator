import { useEffect, useRef, useState } from 'react';
import { announce } from '../lib/announce';
import { t, type MessageKey } from '../lib/i18n';
import { clearProviderKey, openExternal, setProviderKey, toAppError } from '../lib/ipc';
import type { ProviderId, ProviderStatus } from '../lib/types';
import { inOrder } from '../lib/useSettings';
import { Button } from '../ui/Button';
import { TextField } from '../ui/TextField';
import { InlineAction } from './InlineAction';
import { Row } from './Row';

/** Where a key for the service comes from. */
const KEY_PAGES: Partial<Record<ProviderId, { label: MessageKey; url: string }>> = {
  deepl: { label: 'keyPage.deepl', url: 'https://www.deepl.com/pro-api' },
  google: { label: 'keyPage.google', url: 'https://cloud.google.com/translate' },
  libretranslate: { label: 'keyPage.libretranslate', url: 'https://portal.libretranslate.com' },
};

/**
 * The key goes straight to Windows Credential Manager and never comes back
 * into the page (invariant 7): the core only says whether one is saved.
 */
export function KeyRow({
  provider,
  status,
  onSaved,
}: {
  provider: ProviderId;
  status: ProviderStatus | null;
  onSaved: () => void;
}) {
  const [fault, setFault] = useState<string | null>(null);
  // Raised after each save: the field starts empty again, without the key in it.
  const [round, setRound] = useState(0);
  const field = useRef<HTMLInputElement>(null);
  const saved = status?.keyReady ?? false;
  const other = status?.otherKeyAddress ?? null;
  const page = KEY_PAGES[provider];
  const optional = provider === 'libretranslate' || provider === 'llm';
  const label = optional ? t('key.labelOptional') : t('key.label');

  const store = (task: () => Promise<void>, done: string) => {
    inOrder(task)
      .then(() => {
        setFault(null);
        // The new, empty field takes over the focus of the old one.
        const hadFocus = document.activeElement === field.current;
        setRound((count) => count + 1);
        if (hadFocus) requestAnimationFrame(() => field.current?.focus());
        announce(done);
        onSaved();
      })
      .catch((thrown: unknown) => setFault(toAppError(thrown).message));
  };

  const hint = () => {
    if (fault) return fault;
    if (!saved && other !== null) {
      return other === ''
        ? t('key.otherAddressUnknown')
        : t('key.otherAddress', { address: other });
    }
    if (!saved && page) {
      return (
        <InlineAction onClick={() => void openExternal(page.url).catch(() => undefined)}>
          {t(page.label)}
        </InlineAction>
      );
    }
    return t('key.hint');
  };

  return (
    <Row label={label} hint={hint()} faulty={fault !== null}>
      {(names) => (
        <>
          <TextField
            {...names}
            key={round}
            ref={field}
            type="password"
            short={saved}
            value={null}
            onDone={(key) => {
              if (key) store(() => setProviderKey(provider, key), t('key.saved'));
            }}
            placeholder={saved ? t('key.placeholderSaved') : t('key.placeholder')}
            faulty={fault !== null}
          />
          {saved ? (
            <RemoveButton
              onRemove={() => {
                field.current?.focus();
                store(() => clearProviderKey(provider), t('key.removed'));
              }}
            />
          ) : null}
        </>
      )}
    </Row>
  );
}

/** Asks once, in its own place: a removed key cannot be brought back. */
function RemoveButton({ onRemove }: { onRemove: () => void }) {
  const [asking, setAsking] = useState(false);
  useEffect(() => {
    if (asking) announce(t('key.removeConfirm'));
  }, [asking]);

  return (
    <Button
      kind={asking ? 'ask' : 'remove'}
      aria-label={asking ? undefined : t('key.remove')}
      onBlur={() => setAsking(false)}
      onKeyDown={(event) => {
        if (event.key === 'Escape') setAsking(false);
      }}
      onClick={(event) => {
        // The second half of a double click is no answer.
        if (asking && event.detail > 1) return;
        if (asking) onRemove();
        else setAsking(true);
      }}
    >
      {asking ? t('key.removeConfirm') : t('key.removeShort')}
    </Button>
  );
}
