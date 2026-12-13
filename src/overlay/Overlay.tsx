import { useCallback, useEffect, useMemo, useState } from 'react';
import {
  cancelCapture,
  closeOverlay,
  getCaptureFrame,
  getSettings,
  onProgress,
  toAppError,
  translateRegion,
} from '../lib/ipc';
import {
  cssToPhysicalRect,
  isUsableSelection,
  overlayScale,
  physicalToCssRect,
  type OverlayView,
} from '../lib/coords';
import { t } from '../lib/i18n';
import { changeTextScale } from '../lib/textScale';
import { languageName } from '../lib/languages';
import { SelectionLayer } from './SelectionLayer';
import { ResultLayer } from './ResultLayer';
import { selectionTone } from './colors';
import type {
  AppError,
  CaptureFrameInfo,
  ProgressEvent,
  Rect,
  TranslateResult,
} from '../lib/types';

type Phase =
  | { kind: 'loading' }
  | { kind: 'selecting' }
  | { kind: 'working'; rect_css: Rect }
  | { kind: 'result'; rect_css: Rect; result: TranslateResult }
  | { kind: 'failed'; rect_css: Rect | null; error: AppError };

/** NFR-P2: a spinner on every sub-second capture is worse than none. */
const PROGRESS_DELAY_MS = 300;

export function Overlay() {
  const [frame, setFrame] = useState<CaptureFrameInfo | null>(null);
  const [phase, setPhase] = useState<Phase>({ kind: 'loading' });
  const [showProgress, setShowProgress] = useState(false);
  const [stage, setStage] = useState<ProgressEvent['stage']>('ocr');
  const [textScale, setTextScale] = useState(100);

  const view: OverlayView | null = useMemo(
    () =>
      frame
        ? {
            virtualBounds: frame.virtualBounds,
            scaleFactor: overlayScale(frame.scaleFactor, window.devicePixelRatio),
          }
        : null,
    [frame],
  );

  /* ------------------------------------------------------------ teardown -- */

  // NFR-R1: the user is never trapped behind a full-screen window. Dismissal
  // must work from every phase, including `failed`.
  const dismiss = useCallback(() => {
    void cancelCapture()
      .catch(() => undefined)
      .finally(() => void closeOverlay().catch(() => undefined));
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') dismiss();
      // Text size, live: the translation on screen resizes as you press.
      if (event.key === '+' || event.key === '=' || event.key === '-') {
        void changeTextScale(event.key === '-' ? -1 : 1)
          .then(setTextScale)
          .catch(() => undefined);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [dismiss]);

  /* --------------------------------------------------------------- setup -- */

  useEffect(() => {
    getSettings()
      .then((settings) => setTextScale(settings.textScale))
      .catch(() => undefined);
  }, []);

  useEffect(() => {
    let cancelled = false;
    getCaptureFrame()
      .then((info) => {
        if (cancelled) return;
        setFrame(info);
        setPhase({ kind: 'selecting' });
      })
      .catch((thrown: unknown) => {
        if (cancelled) return;
        setPhase({ kind: 'failed', rect_css: null, error: toAppError(thrown) });
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    // The event only names the stage. *Whether* to show progress is the
    // 300 ms timer's call (NFR-P2), so a fast capture never flashes a spinner.
    const pending = onProgress((event) => setStage(event.stage));
    return () => {
      void pending.then((unlisten) => unlisten());
    };
  }, []);

  /* ------------------------------------------------------------ pipeline -- */

  const handleSelectionStart = useCallback(() => {
    // FR-26: a new drag clears the previous result and returns to selecting.
    setShowProgress(false);
    setPhase({ kind: 'selecting' });
  }, []);

  const handleSelected = useCallback(
    (rect_css: Rect) => {
      if (!view) return;

      // THE conversion. Physical pixels from here down — nothing rescales again.
      const rect_physical = cssToPhysicalRect(rect_css, view);

      // FR-25: a mis-click is not a request. Stay in selecting, say nothing.
      if (!isUsableSelection(rect_physical)) {
        setPhase({ kind: 'selecting' });
        return;
      }

      setPhase({ kind: 'working', rect_css });
      setStage('ocr');

      const progressTimer = window.setTimeout(() => setShowProgress(true), PROGRESS_DELAY_MS);

      translateRegion(rect_physical)
        .then((result) => setPhase({ kind: 'result', rect_css, result }))
        .catch((thrown: unknown) =>
          setPhase({ kind: 'failed', rect_css, error: toAppError(thrown) }),
        )
        .finally(() => {
          window.clearTimeout(progressTimer);
          setShowProgress(false);
        });
    },
    [view],
  );

  /* ---------------------------------------------------------------- view -- */

  if (phase.kind === 'failed' && !frame) {
    return <FatalError error={phase.error} onDismiss={dismiss} />;
  }

  if (!frame || !view) return null;

  // The frozen frame is rendered at 1:1 physical pixels: its CSS size is the
  // virtual desktop converted at the ratio this page renders at (ADR-0004).
  const frame_css = physicalToCssRect(frame.virtualBounds, view);

  const frozenSelection_css =
    phase.kind === 'working' || phase.kind === 'result'
      ? phase.rect_css
      : phase.kind === 'failed'
        ? phase.rect_css
        : null;

  // TD-06: when segments could not be matched back onto OCR lines, the panel is
  // the only honest surface. A translation on the wrong button is worse than none.
  const inPlaceLines =
    phase.kind === 'result' && phase.result.alignmentOk ? phase.result.lines : [];
  const tone =
    phase.kind === 'result' ? selectionTone(phase.result.lines.map((l) => l.background)) : null;

  return (
    <div className="relative h-full w-full overflow-hidden">
      <img
        src={frame.frameUrl}
        alt=""
        draggable={false}
        className="absolute left-0 top-0 max-w-none select-none"
        style={{ width: frame_css.w, height: frame_css.h }}
      />

      <SelectionLayer
        enabled={phase.kind !== 'working'}
        frozenSelection_css={frozenSelection_css}
        tone={tone}
        onSelectionStart={handleSelectionStart}
        onSelected={handleSelected}
      />

      {inPlaceLines.length > 0 ? (
        <ResultLayer lines={inPlaceLines} view={view} textScale={textScale} />
      ) : null}

      {phase.kind === 'working' && showProgress ? (
        <Working rect_css={phase.rect_css} stage={stage} />
      ) : null}

      {phase.kind === 'result' ? (
        <ResultNote rect_css={phase.rect_css} result={phase.result} />
      ) : null}

      {phase.kind === 'failed' && phase.rect_css ? (
        <InlineError rect_css={phase.rect_css} error={phase.error} />
      ) : null}

      <Hint
        again={phase.kind === 'result' || phase.kind === 'failed'}
        monitor_css={primaryMonitor_css(frame, view)}
      />
    </div>
  );
}

function Working({ rect_css, stage }: { rect_css: Rect; stage: ProgressEvent['stage'] }) {
  return (
    <div
      className="pointer-events-none absolute flex items-center justify-center"
      style={{ left: rect_css.x, top: rect_css.y, width: rect_css.w, height: rect_css.h }}
    >
      <span className="rounded bg-black/75 px-3 py-1.5 text-xs text-white">
        {stage === 'ocr' ? t('overlay.reading') : t('overlay.translating')}
      </span>
    </div>
  );
}

/**
 * Whatever the outcome, the user is told where the result is. A capture that
 * ends with nothing on screen and no explanation reads as "broken".
 */
function ResultNote({ rect_css, result }: { rect_css: Rect; result: TranslateResult }) {
  if (result.error) {
    return (
      <InlineError rect_css={rect_css} error={result.error} footnote={t('overlay.readFootnote')} />
    );
  }
  let message: string | null = null;
  if (result.sameLanguage) {
    message = t('result.alreadyIn', { language: languageName(result.targetLang) });
  } else if (!result.alignmentOk) {
    message = t('overlay.inPanel');
  }
  if (!message) return null;
  return (
    <div
      className="pointer-events-none absolute max-w-sm rounded-md bg-zinc-900/95 px-3 py-2 text-xs text-white shadow-lg"
      style={{ left: rect_css.x, top: rect_css.y + rect_css.h + 8 }}
    >
      {message}
    </div>
  );
}

/**
 * FR-35 / FR-44: an error keeps the overlay open so the user can re-select, and
 * always names an action when there is one.
 */
function InlineError({
  rect_css,
  error,
  footnote,
}: {
  rect_css: Rect;
  error: AppError;
  footnote?: string;
}) {
  return (
    <div
      className="pointer-events-none absolute max-w-sm rounded-md bg-zinc-900/95 px-3 py-2 text-xs text-white shadow-lg"
      style={{ left: rect_css.x, top: rect_css.y + rect_css.h + 8 }}
    >
      <p>{error.message}</p>
      {error.action ? <p className="mt-1 text-zinc-300">{error.action}</p> : null}
      {footnote ? <p className="mt-1 text-zinc-400">{footnote}</p> : null}
    </div>
  );
}

/** The frame never arrived, so there is nothing to select over — offer the way out. */
function FatalError({ error, onDismiss }: { error: AppError; onDismiss: () => void }) {
  return (
    <div className="flex h-full w-full items-center justify-center bg-black/70">
      <div className="max-w-md rounded-lg bg-zinc-900 px-5 py-4 text-sm text-white shadow-xl">
        <p>{error.message}</p>
        {error.action ? <p className="mt-2 text-zinc-300">{error.action}</p> : null}
        <button
          type="button"
          onClick={onDismiss}
          className="mt-4 rounded bg-white/10 px-3 py-1.5 text-xs hover:bg-white/20"
        >
          {t('panel.closeEsc')}
        </button>
      </div>
    </div>
  );
}

/**
 * The primary monitor in overlay CSS pixels. The overlay spans the whole
 * virtual desktop, so "centred in the window" would put the hint on the seam
 * between two monitors.
 */
function primaryMonitor_css(frame: CaptureFrameInfo, view: OverlayView): Rect {
  const monitor = frame.monitors.find((m) => m.isPrimary) ?? frame.monitors[0];
  return physicalToCssRect(monitor ? monitor.bounds : frame.virtualBounds, view);
}

function Hint({ again, monitor_css }: { again: boolean; monitor_css: Rect }) {
  return (
    <div
      className="pointer-events-none absolute -translate-x-1/2 rounded-full bg-black/60 px-3 py-1 text-xs text-white/90"
      style={{ left: monitor_css.x + monitor_css.w / 2, top: monitor_css.y + monitor_css.h - 48 }}
    >
      {again ? t('overlay.hintAgain') : t('overlay.hintFirst')}
    </div>
  );
}
