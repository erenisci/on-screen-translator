import { useCallback, useEffect, useState } from 'react';
import {
  closePanel,
  copyToClipboard,
  getPanelResult,
  getSettings,
  onResult,
  onSettingsChanged,
  retranslate,
  toAppError,
} from '../lib/ipc';
import { t } from '../lib/i18n';
import { changeTextScale } from '../lib/textScale';
import { LANGUAGES, languageName, normalizeLang } from '../lib/languages';
import type { AppError, TranslateResult } from '../lib/types';

/**
 * The copyable companion to the overlay (F8).
 *
 * Deliberately independent of the overlay: closing one does not close the other,
 * so a translation can stay on screen while the user re-selects, and stays
 * copyable after `Esc`.
 */
export function Panel() {
  const [result, setResult] = useState<TranslateResult | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [busy, setBusy] = useState(false);
  const [textScale, setTextScale] = useState(100);

  // Text size (Settings, A−/A+): only the two text blocks scale. The header,
  // labels and buttons keep their size — the window was sized for the text.
  useEffect(() => {
    getSettings()
      .then((settings) => setTextScale(settings.textScale))
      .catch(() => undefined);
    const pending = onSettingsChanged((settings) => setTextScale(settings.textScale));
    return () => {
      void pending.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    getPanelResult()
      .then((initial) => {
        if (initial) setResult(initial);
      })
      .catch((thrown: unknown) => setError(toAppError(thrown)));

    const pending = onResult((next) => {
      setResult(next);
      setError(null);
    });
    return () => {
      void pending.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') void closePanel().catch(() => undefined);
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  /** FR-54: reuses the cached OCR text — no re-capture, no re-OCR. */
  const handleRetranslate = useCallback((target: string) => {
    setBusy(true);
    retranslate(target)
      .then((next) => {
        setResult(next);
        setError(null);
      })
      // The existing translation stays on screen; the failure is inline (F8).
      .catch((thrown: unknown) => setError(toAppError(thrown)))
      .finally(() => setBusy(false));
  }, []);

  // A translation failure arrives inside the result (invariant 9); a failure
  // of the panel's own calls arrives separately. Either is shown the same way.
  const problem = error ?? result?.error ?? null;

  return (
    <div className="flex h-full flex-col rounded-lg border border-black/10 dark:border-white/10">
      <header
        // The panel is frameless: this strip is how it gets moved.
        data-tauri-drag-region
        className="flex cursor-move items-center justify-between gap-2 border-b border-black/10 px-3 py-1.5 text-xs dark:border-white/10"
      >
        <span data-tauri-drag-region className="truncate opacity-70">
          {result
            ? `${result.sourceLang === 'auto' ? t('panel.detected') : languageName(result.sourceLang)} → ${languageName(result.targetLang)}`
            : t('panel.translation')}
        </span>
        <button
          type="button"
          onClick={() => void closePanel().catch(() => undefined)}
          className="rounded px-1.5 py-0.5 hover:bg-black/10 dark:hover:bg-white/10"
          aria-label={t('panel.close')}
          title={t('panel.closeEsc')}
        >
          ✕
        </button>
      </header>

      {!result ? (
        <div className="flex flex-1 items-center justify-center p-4 text-xs opacity-60">
          {problem ? problem.message : t('panel.waiting')}
        </div>
      ) : (
        <div className="flex min-h-0 flex-1 flex-col gap-3 p-3 text-sm">
          {problem ? (
            <div className="rounded bg-amber-500/15 px-2 py-1.5 text-xs" role="alert">
              <p>{problem.message}</p>
              {problem.action ? <p className="mt-0.5 opacity-70">{problem.action}</p> : null}
            </div>
          ) : null}

          {result.sameLanguage ? (
            <p className="text-xs opacity-70">
              {t('result.alreadyIn', { language: languageName(result.targetLang) })}
            </p>
          ) : null}

          {!result.error && !result.sameLanguage ? (
            <TextBlock
              label={t('panel.translation')}
              text={result.fullTranslation}
              emphasis
              textScale={textScale}
            />
          ) : null}
          {/* FR-44: even when translation failed, the extracted source stays here, copyable. */}
          <TextBlock label={t('panel.original')} text={result.fullSource} textScale={textScale} />

          <footer className="flex items-center gap-2 text-xs">
            <RetranslateControl
              current={result.targetLang}
              disabled={busy}
              onRetranslate={handleRetranslate}
            />
            {busy ? <span className="opacity-60">{t('overlay.translating')}</span> : null}
            <TextSizeButtons />
          </footer>
        </div>
      )}
    </div>
  );
}

/** Base sizes at 100%: the translation reads larger than the original. */
const TRANSLATION_PX = 16;
const SOURCE_PX = 14;

function TextBlock({
  label,
  text,
  emphasis,
  textScale,
}: {
  label: string;
  text: string;
  emphasis?: boolean;
  textScale: number;
}) {
  const [copied, setCopied] = useState(false);

  const handleCopy = useCallback(() => {
    copyToClipboard(text)
      .then(() => {
        setCopied(true);
        window.setTimeout(() => setCopied(false), 1200);
      })
      .catch(() => undefined);
  }, [text]);

  return (
    <section
      // Each block is as tall as its text; spare room goes to the translation,
      // and when both overflow they shrink together and scroll.
      className={`flex min-h-0 flex-col gap-1 ${emphasis ? 'flex-[1_1_auto]' : 'flex-[0_1_auto]'}`}
    >
      <div className="flex items-center justify-between text-xs opacity-60">
        <span>{label}</span>
        <button
          type="button"
          onClick={handleCopy}
          className="rounded px-1.5 py-0.5 hover:bg-black/10 dark:hover:bg-white/10"
        >
          {copied ? t('panel.copied') : t('panel.copy')}
        </button>
      </div>
      {/* Scrolls rather than growing the window past a sane height (F8). */}
      <div
        className={`otr-selectable min-h-0 flex-1 overflow-y-auto whitespace-pre-wrap rounded bg-black/5 p-2 dark:bg-white/5 ${
          emphasis ? '' : 'opacity-75'
        }`}
        style={{
          fontSize: ((emphasis ? TRANSLATION_PX : SOURCE_PX) * textScale) / 100,
          lineHeight: 1.5,
        }}
      >
        {text}
      </div>
    </section>
  );
}

/** A−/A+: the same setting as Settings → Text size, one step at a time. */
function TextSizeButtons() {
  const step = (direction: 1 | -1) => void changeTextScale(direction).catch(() => undefined);
  const button =
    'h-6 min-w-7 rounded border border-black/15 px-1.5 hover:bg-black/10 dark:border-white/15 dark:hover:bg-white/10';
  return (
    <div className="ml-auto flex items-center gap-1" role="group" aria-label={t('field.textSize')}>
      <button type="button" className={button} title={t('panel.smaller')} onClick={() => step(-1)}>
        A−
      </button>
      <button
        type="button"
        className={`${button} font-semibold`}
        title={t('panel.larger')}
        onClick={() => step(1)}
      >
        A+
      </button>
    </div>
  );
}

function RetranslateControl({
  current,
  disabled,
  onRetranslate,
}: {
  current: string;
  disabled: boolean;
  onRetranslate: (target: string) => void;
}) {
  const code = normalizeLang(current);
  const known = LANGUAGES.some((l) => l.code === code);
  return (
    <label className="flex items-center gap-1.5">
      <span className="opacity-60">{t('panel.translateTo')}</span>
      <select
        value={known ? code : ''}
        disabled={disabled}
        onChange={(event) => onRetranslate(event.target.value)}
        className="rounded border border-black/15 bg-transparent px-1 py-0.5 dark:border-white/15 dark:bg-zinc-900"
      >
        {!known ? <option value="">{current}</option> : null}
        {LANGUAGES.map((language) => (
          <option key={language.code} value={language.code}>
            {language.native}
          </option>
        ))}
      </select>
    </label>
  );
}
