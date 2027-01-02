import { useState } from 'react';
import sign from '../../src-tauri/icons/drawings/48.svg';
import { announce } from '../lib/announce';
import { APP_NAME, REPO_URL } from '../lib/app';
import { t } from '../lib/i18n';
import {
  checkUpdate,
  installUpdate,
  openExternal,
  openLogFolder,
  quitApp,
  toAppError,
} from '../lib/ipc';
import type { AppError } from '../lib/types';
import { Button } from '../ui/Button';
import { Good } from './Good';
import { InlineAction } from './InlineAction';
import { Hint, Row } from './Row';

export function About({
  version,
  onHowTo,
  onFault,
}: {
  version: string;
  onHowTo: () => void;
  onFault: (error: AppError) => void;
}) {
  const rows = [
    { label: t('about.howto'), hint: t('about.howtoHint'), press: onHowTo },
    {
      label: t('about.source'),
      hint: REPO_URL.replace('https://', ''),
      press: () => void openExternal(REPO_URL).catch((e: unknown) => onFault(toAppError(e))),
    },
    {
      label: t('about.logs'),
      hint: t('about.logsHint'),
      press: () => void openLogFolder().catch((e: unknown) => onFault(toAppError(e))),
    },
  ];
  return (
    <>
      <Product version={version} />
      {rows.map(({ label, hint, press }) => (
        <Row key={label} low label={label} hint={hint} labelsControl={false}>
          {(names) => (
            <Button {...names} aria-label={t('about.openNamed', { what: label })} onClick={press}>
              {t('about.open')}
            </Button>
          )}
        </Row>
      ))}
      <Row low label={t('about.quit')} hint={t('about.quitHint')} labelsControl={false}>
        {(names) => (
          <Button {...names} onClick={() => void quitApp().catch(() => undefined)}>
            {t('about.quit')}
          </Button>
        )}
      </Row>
      <p className="pt-3 text-[12px] leading-[18px] text-soft select-text">
        {[
          t('privacy.picture'),
          t('privacy.text'),
          t('privacy.noTracking'),
          t('about.license'),
        ].join(' ')}
      </p>
    </>
  );
}

type UpdateState =
  | { kind: 'idle' }
  | { kind: 'checking' }
  | { kind: 'upToDate' }
  | { kind: 'available'; version: string }
  | { kind: 'installing'; version: string }
  /** `version`: found already, so the button offers it once more. */
  | { kind: 'failed'; error: AppError; version: string | null };

/**
 * Sign, name, version, and the only way to an update (ADR-0010): one press
 * asks GitHub, the next one installs. The installer checks the signature,
 * closes the app and starts it again.
 */
function Product({ version }: { version: string }) {
  const [state, setState] = useState<UpdateState>({ kind: 'idle' });

  const failed = (found: string | null) => (thrown: unknown) => {
    const error = toAppError(thrown);
    setState({ kind: 'failed', error, version: found });
    announce(error.message);
  };
  const check = () => {
    setState({ kind: 'checking' });
    checkUpdate()
      .then((found) => {
        setState(
          found.version ? { kind: 'available', version: found.version } : { kind: 'upToDate' },
        );
        announce(
          found.version ? t('update.available', { version: found.version }) : t('update.upToDate'),
        );
      })
      .catch(failed(null));
  };
  const install = (found: string) => {
    setState({ kind: 'installing', version: found });
    announce(t('update.installing', { version: found }));
    installUpdate().catch(failed(found));
  };

  const hint = () => {
    switch (state.kind) {
      case 'idle':
      case 'checking':
        return t('update.hint');
      case 'upToDate':
        return <Good>{t('update.upToDate')}</Good>;
      case 'available':
        return (
          <span className="text-ink">{t('update.available', { version: state.version })}</span>
        );
      case 'installing':
        return t('update.installing', { version: state.version });
      case 'failed': {
        const { message, actionUrl } = state.error;
        return (
          <>
            {message}{' '}
            {actionUrl ? (
              <InlineAction onClick={() => void openExternal(actionUrl).catch(() => undefined)}>
                {t('update.manual')}
              </InlineAction>
            ) : null}
          </>
        );
      }
    }
  };
  const found =
    state.kind === 'available' || state.kind === 'installing' || state.kind === 'failed'
      ? state.version
      : null;
  const busy = state.kind === 'checking' || state.kind === 'installing';

  return (
    <div className="flex items-center gap-4 border-b border-line pt-2 pb-4">
      <img src={sign} alt="" width={48} height={48} draggable={false} />
      <div className="min-w-0 flex-1">
        <h2 className="text-[16px] leading-[22px] font-semibold">{APP_NAME}</h2>
        <p className="text-hint text-soft select-text">{t('about.version', { version })}</p>
        <Hint faulty={state.kind === 'failed'}>{hint()}</Hint>
      </div>
      <Button
        kind={found ? 'first' : 'plain'}
        off={busy}
        onClick={found ? () => install(found) : check}
      >
        {state.kind === 'checking'
          ? t('update.checking')
          : state.kind === 'installing'
            ? t('update.updating')
            : found
              ? t('update.install')
              : t('update.check')}
      </Button>
    </div>
  );
}
