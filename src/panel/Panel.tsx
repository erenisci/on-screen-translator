import { useCallback, useEffect, useRef, useState } from 'react';
import { announce } from '../lib/announce';
import { APP_NAME } from '../lib/app';
import { commandFor, hasMarkedText, isListOpen } from '../lib/commands';
import { t } from '../lib/i18n';
import {
  closeOverlay,
  closePanel,
  getPanelContent,
  onPanelFault,
  onResult,
  onSettingsChanged,
  openExternal,
  openSettings,
  retranslate,
  toAppError,
} from '../lib/ipc';
import { languageName } from '../lib/languages';
import { remedyButton } from '../lib/remedy';
import { stepTextScale, TEXT_SCALES } from '../lib/textScale';
import type { AppError, Remedy, TranslateResult } from '../lib/types';
import { useCopy } from '../lib/useCopy';
import { useLatest, useSettings } from '../lib/useSettings';
import { Button } from '../ui/Button';
import { CopyWords } from '../ui/CopyWords';
import { Fault } from '../ui/Fault';
import { Icon } from '../ui/Icon';
import { LanguageSelect } from '../ui/LanguageSelect';
import {
  EMPTY_PANEL,
  withContent,
  withFault,
  withRejection,
  withResult,
  type PanelState,
} from './panelState';

/**
 * Both texts to read at ease and to copy, and the place to change the language
 * (F8). It belongs to its capture and goes with it, unless it is kept open.
 */
export function Panel() {
  const { settings, change } = useSettings();
  const [state, setState] = useState<PanelState>(EMPTY_PANEL);
  const [loaded, setLoaded] = useState(false);
  /** The language being translated into, while it is. */
  const [busy, setBusy] = useState<string | null>(null);
  /** The person was sent to Settings, and came back or changed something there. */
  const [settingsSeen, setSettingsSeen] = useState(false);
  const sentToSettings = useRef(false);
  const languages = useRef<HTMLSelectElement>(null);
  const { copied, error: copyError, copy, clearError } = useCopy();

  const { result, failedChange, fault } = state;
  const scale = settings?.textScale ?? 100;

  /* --------------------------------------------------------- what comes in -- */

  const receive = useCallback(
    (next: TranslateResult) => {
      setState((before) => withResult(before, next));
      setLoaded(true);
      sentToSettings.current = false;
      setSettingsSeen(false);
      clearError();
      // A fault speaks for itself: role=alert.
      if (!next.error) announce(wordsOf(next));
    },
    [clearError],
  );

  useEffect(() => {
    const listening = [
      onResult(receive),
      onPanelFault((error) => {
        setState(withFault(error));
        setLoaded(true);
      }),
      onSettingsChanged(() => {
        if (sentToSettings.current) setSettingsSeen(true);
      }),
    ];
    getPanelContent()
      .then((content) => setState((before) => withContent(before, content)))
      .catch((thrown: unknown) => setState(withFault(toAppError(thrown))))
      .finally(() => setLoaded(true));

    const back = () => {
      if (sentToSettings.current) setSettingsSeen(true);
    };
    window.addEventListener('focus', back);
    return () => {
      window.removeEventListener('focus', back);
      for (const pending of listening) void pending.then((unlisten) => unlisten());
    };
  }, [receive]);

  /* ------------------------------------------------------------- commands -- */

  const close = () => {
    // The overlay first: closing this window ends its page, and with it
    // everything it still wanted to say.
    void closeOverlay()
      .catch(() => undefined)
      .then(() => closePanel())
      .catch(() => undefined);
  };

  /** FR-54: the text that was read, once more. No new capture, no new reading. */
  const translateInto = (target: string) => {
    if (busy) return;
    const hadFocus = document.activeElement === languages.current;
    setBusy(target);
    announce(t('overlay.translating'));
    retranslate(target)
      // The same result also comes as an event, which is what speaks.
      .then((next) => setState((before) => withResult(before, next)))
      .catch((thrown: unknown) =>
        setState((before) => withRejection(before, target, toAppError(thrown))),
      )
      .finally(() => {
        setBusy(null);
        // A locked select loses the focus; the keyboard goes on where it was.
        if (hadFocus) requestAnimationFrame(() => languages.current?.focus());
      });
  };

  const help = (remedy: Remedy, target: string) => {
    if (remedy === 'try_again') {
      translateInto(target);
    } else if (remedy === 'open_settings' || remedy === 'change_shortcut') {
      sentToSettings.current = true;
      void openSettings(remedy === 'open_settings' ? 'translation' : 'general').catch(
        () => undefined,
      );
    } else {
      void openExternal('ms-settings:regionlanguage').catch(() => undefined);
    }
  };

  const copyTranslation = () => {
    if (busy) return;
    if (result?.fullTranslation) copy('translation', result.fullTranslation);
    else if (result) copy('original', result.fullSource);
  };
  const resize = (direction: 1 | -1) => {
    const textScale = stepTextScale(scale, direction);
    if (textScale === scale) return;
    change({ textScale });
    announce(t('announce.textSize', { pct: textScale }));
  };

  const onKey = useLatest((event: KeyboardEvent) => {
    const command = commandFor(event);
    if (command === 'close') {
      if (!isListOpen()) close();
    } else if (command === 'copyTranslation') {
      if (hasMarkedText()) return;
      event.preventDefault();
      copyTranslation();
    } else if (command === 'copyOriginal') {
      event.preventDefault();
      if (result) copy('original', result.fullSource);
    } else if (command === 'larger' || command === 'smaller') {
      if (result) resize(command === 'larger' ? 1 : -1);
    }
  });
  useEffect(() => {
    const listener = (event: KeyboardEvent) => onKey.current(event);
    window.addEventListener('keydown', listener);
    return () => window.removeEventListener('keydown', listener);
  }, [onKey]);

  /* ----------------------------------------------------------------- view -- */

  const faultBlock = (
    message: string,
    helpText: string | undefined,
    error: AppError,
    target: string,
  ) => {
    const button = remedyButton(error.remedy, settingsSeen);
    return (
      <Fault
        form="block"
        message={message}
        help={helpText}
        button={
          button && {
            ...button,
            onPress: () => help(button.remedy, target),
            busy: busy ? t('overlay.translating') : undefined,
          }
        }
      />
    );
  };

  return (
    <div className="flex h-full flex-col overflow-hidden rounded-window border border-window-edge bg-page">
      <header
        // The panel has no title bar: this strip is how it is moved.
        data-tauri-drag-region
        className="flex h-12 shrink-0 items-center gap-2 border-line bg-side pr-2 pl-[18px] forced-colors:border-b"
      >
        {result ? (
          <>
            <SourceName lang={result.sourceLang} />
            <Icon name="arrowRight" size={12} className="max-[340px]:hidden" />
            <LanguageSelect
              ref={languages}
              marked
              aria-label={t('field.target')}
              value={busy ?? failedChange?.target ?? result.targetLang}
              disabled={busy !== null}
              onChange={(target) => {
                if (target) translateInto(target);
              }}
            />
          </>
        ) : (
          <b data-tauri-drag-region className="font-semibold">
            {APP_NAME}
          </b>
        )}
        <span data-tauri-drag-region className="h-full flex-1" />
        {result && settings ? (
          <Button
            small
            kind={settings.keepPanel ? 'chosen' : 'quiet'}
            aria-pressed={settings.keepPanel}
            title={t('panel.keepOpenTip')}
            onClick={() => change({ keepPanel: !settings.keepPanel })}
          >
            <Icon name="pin" />
            {/* Pulled narrow, the header keeps its buttons and gives up words. */}
            <span className="max-[420px]:sr-only">{t('panel.keepOpen')}</span>
          </Button>
        ) : null}
        <Button
          small
          kind="quiet"
          aria-label={t('panel.close')}
          title={t('panel.closeTip')}
          onClick={() => void closePanel().catch(() => undefined)}
        >
          <Icon name="dismiss" />
        </Button>
      </header>

      <main className="min-h-0 flex-1 overflow-y-auto">
        {copyError ? (
          <Divided>
            <Fault form="block" message={copyError.message} help={copyError.action} />
          </Divided>
        ) : null}

        {fault ? (
          <Fault form="block" message={fault.message} help={fault.action} />
        ) : !result ? (
          loaded ? (
            <p className="p-[18px] text-soft">{t('panel.waiting')}</p>
          ) : null
        ) : (
          <>
            {failedChange ? (
              <Divided>
                {faultBlock(
                  t('panel.changeFailed', { language: languageName(failedChange.target) }),
                  `${failedChange.error.message} ${t('panel.earlierKept')}`,
                  failedChange.error,
                  failedChange.target,
                )}
              </Divided>
            ) : null}
            {result.error ? (
              faultBlock(result.error.message, result.error.action, result.error, result.targetLang)
            ) : (
              <TextSection
                heading={busy ? t('overlay.translating') : t('panel.translation')}
                text={
                  result.sameLanguage
                    ? t('result.alreadyIn', { language: languageName(result.targetLang) })
                    : result.fullTranslation
                }
                lang={result.sameLanguage ? undefined : result.targetLang}
                size={(18 * scale) / 100}
                lineHeight={26 / 18}
                className="font-medium text-ink"
                copy={
                  result.sameLanguage
                    ? undefined
                    : {
                        name: t('panel.copyTranslation'),
                        tip: t('panel.copyTranslationTip'),
                        copied: copied === 'translation',
                        off: busy !== null,
                        onPress: copyTranslation,
                      }
                }
              />
            )}
            <div className="border-t border-line">
              <TextSection
                heading={t('panel.original')}
                text={result.fullSource}
                lang={result.sourceLang === 'auto' ? undefined : result.sourceLang}
                size={(14 * scale) / 100}
                lineHeight={20 / 14}
                className="text-soft"
                copy={{
                  name: t('panel.copyOriginal'),
                  tip: t('panel.copyOriginalTip'),
                  copied: copied === 'original',
                  off: false,
                  onPress: () => copy('original', result.fullSource),
                }}
              />
            </div>
          </>
        )}
      </main>

      {result ? (
        <footer
          role="group"
          aria-label={t('field.textSize')}
          className="flex shrink-0 justify-end gap-2 px-3 pb-3"
        >
          <Button
            small
            className="w-10"
            aria-label={t('panel.smaller')}
            title={t('panel.smallerTip')}
            off={scale <= TEXT_SCALES[0]}
            onClick={() => resize(-1)}
          >
            A−
          </Button>
          <Button
            small
            className="w-10"
            aria-label={t('panel.larger')}
            title={t('panel.largerTip')}
            off={scale >= (TEXT_SCALES.at(-1) ?? scale)}
            onClick={() => resize(1)}
          >
            A+
          </Button>
        </footer>
      ) : null}
    </div>
  );
}

/** What a screen reader says of a new result. */
function wordsOf(result: TranslateResult): string {
  if (result.sameLanguage) {
    return t('result.alreadyIn', { language: languageName(result.targetLang) });
  }
  return t('announce.translation', { text: result.fullTranslation });
}

/** Gives way when the header gets narrow; the select beside it never does. */
function SourceName({ lang }: { lang: string }) {
  const name = lang === 'auto' ? t('panel.unknownSource') : languageName(lang);
  return (
    <span data-tauri-drag-region title={name} className="min-w-0 truncate max-[340px]:hidden">
      <span className="sr-only">{t('panel.sourceName', { language: name })}</span>
      <span aria-hidden data-tauri-drag-region>
        {name}
      </span>
    </span>
  );
}

function Divided({ children }: { children: React.ReactNode }) {
  return <div className="border-b border-line">{children}</div>;
}

function TextSection({
  heading,
  text,
  lang,
  size,
  lineHeight,
  className,
  copy,
}: {
  heading: string;
  text: string;
  lang: string | undefined;
  size: number;
  lineHeight: number;
  className: string;
  copy?:
    { name: string; tip: string; copied: boolean; off: boolean; onPress: () => void } | undefined;
}) {
  return (
    <section className="pt-2.5 pr-2 pb-3.5 pl-[18px]">
      <div className="flex min-h-8 items-center justify-between">
        <h2 className="text-hint text-soft">{heading}</h2>
        {copy ? (
          <Button
            kind="quiet"
            aria-label={copy.copied ? t('panel.copied') : copy.name}
            title={copy.tip}
            off={copy.off}
            onClick={copy.onPress}
          >
            <CopyWords copied={copy.copied} />
          </Button>
        ) : null}
      </div>
      <p
        lang={lang}
        dir="auto"
        className={`pr-2.5 wrap-anywhere whitespace-pre-wrap select-text ${className}`}
        style={{ fontSize: size, lineHeight }}
      >
        {text}
      </p>
    </section>
  );
}
