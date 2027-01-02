import { useCallback, useEffect, useMemo, useState } from 'react';
import { announce } from '../lib/announce';
import { commandFor } from '../lib/commands';
import {
  cancelCapture,
  closeOverlay,
  getCaptureFrame,
  onPanelClosed,
  onProgress,
  onResult,
  openExternal,
  showPanel,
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
import { t, type MessageKey } from '../lib/i18n';
import { stepTextScale } from '../lib/textScale';
import { useCopy } from '../lib/useCopy';
import { useLatest, useSettings } from '../lib/useSettings';
import type {
  AppError,
  CaptureFrameInfo,
  ProgressEvent,
  Rect,
  TranslateResult,
} from '../lib/types';
import { Attached, Note, ResultBar } from './Attached';
import { createCanvasMeasurer } from './fitText';
import { Frame } from './Frame';
import { Hint } from './Hint';
import {
  faultNote,
  isDrawn,
  opensPanel,
  resultNote,
  workingNote,
  type Attachment,
  type NoteAction,
} from './note';
import { around, attachTo, frameAround, screenOf, THIN_FRAME_PX } from './place';
import { placeLines } from './placeLines';
import { RESULT_FONT, ResultLayer } from './ResultLayer';
import { SelectionLayer } from './SelectionLayer';
import { useSize } from './useSize';

type Phase =
  | { kind: 'loading' }
  /** The frozen picture never came. */
  | { kind: 'broken'; error: AppError }
  | { kind: 'waiting' }
  | { kind: 'working'; rect_css: Rect }
  | { kind: 'result'; rect_css: Rect; result: TranslateResult }
  | { kind: 'failed'; rect_css: Rect; error: AppError };

/** NFR-P2: a note that flashes by on every sub-second capture is worse than none. */
const PROGRESS_DELAY_MS = 300;

export function Overlay() {
  const { settings, change } = useSettings();
  const [frame, setFrame] = useState<CaptureFrameInfo | null>(null);
  const [phase, setPhase] = useState<Phase>({ kind: 'loading' });
  const [drawing_css, setDrawing] = useState<Rect | null>(null);
  const [isSlow, setIsSlow] = useState(false);
  const [stage, setStage] = useState<ProgressEvent['stage']>('ocr');
  const [panelOpen, setPanelOpen] = useState(false);
  const { copied, error: copyError, copy, clearError } = useCopy();

  const mode = settings?.resultDisplayMode ?? 'both';
  const textScale = settings?.textScale ?? 100;
  const result = phase.kind === 'result' ? phase.result : null;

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

  /* --------------------------------------------------------- what comes in -- */

  useEffect(() => {
    let gone = false;
    getCaptureFrame()
      .then((info) => {
        if (gone) return;
        setFrame(info);
        setPhase({ kind: 'waiting' });
      })
      .catch((thrown: unknown) => {
        if (!gone) setPhase({ kind: 'broken', error: toAppError(thrown) });
      });
    return () => {
      gone = true;
    };
  }, []);

  const modeNow = useLatest(mode);
  useEffect(() => {
    const listening = [
      // The event only names the stage. *Whether* to show it is the 300 ms
      // timer's call (NFR-P2), so a fast capture never flashes a note.
      onProgress((event) => setStage(event.stage)),
      // The language was changed in the panel: panel and picture say the same.
      // A failed one changes nothing here, the earlier translation stays.
      onResult((next) => {
        // Sent exactly when a panel shows it, one that was kept open included.
        setPanelOpen(true);
        if (next.error || modeNow.current === 'panel') return;
        setPhase((now) => (now.kind === 'result' ? { ...now, result: next } : now));
      }),
      onPanelClosed(() => setPanelOpen(false)),
    ];
    return () => {
      for (const pending of listening) void pending.then((unlisten) => unlisten());
    };
  }, [modeNow]);

  /* ------------------------------------------------------------ pipeline -- */

  const read = (rect_css: Rect, rect_physical: Rect) => {
    setPhase({ kind: 'working', rect_css });
    setStage('ocr');
    setPanelOpen(false);
    clearError();
    const slow = window.setTimeout(() => setIsSlow(true), PROGRESS_DELAY_MS);

    translateRegion(rect_physical)
      .then((next) => {
        setPhase({ kind: 'result', rect_css, result: next });
        setPanelOpen((open) => open || opensPanel(next, modeNow.current));
      })
      .catch((thrown: unknown) => setPhase({ kind: 'failed', rect_css, error: toAppError(thrown) }))
      .finally(() => {
        window.clearTimeout(slow);
        setIsSlow(false);
      });
  };

  const handleSelected = (rect_css: Rect) => {
    // THE conversion. Physical pixels from here down — nothing rescales again.
    if (view) read(rect_css, cssToPhysicalRect(rect_css, view));
  };

  const lastRegion = phase.kind === 'waiting' ? (frame?.lastRegion ?? null) : null;

  /* ------------------------------------------------------------- commands -- */

  // NFR-R1: the user is never trapped behind a full-screen window. Dismissal
  // must work from every phase, including `broken`.
  const dismiss = useCallback(() => {
    void cancelCapture()
      .catch(() => closeOverlay())
      .catch(() => undefined);
  }, []);

  const act = (action: NoteAction) => {
    if (action === 'show_panel') {
      showPanel()
        .then(() => setPanelOpen(true))
        .catch(() => undefined);
    } else {
      // Asked for first: the page ends with the overlay, and nothing it still
      // wanted to say would arrive.
      void openExternal('ms-settings:regionlanguage')
        .catch(() => undefined)
        .finally(dismiss);
    }
  };

  const copyResult = () => {
    if (!result) return;
    if (result.fullTranslation) copy('translation', result.fullTranslation);
    else copy('original', result.fullSource);
  };

  const onKey = useLatest((event: KeyboardEvent) => {
    switch (commandFor(event)) {
      case 'close':
        return dismiss();
      case 'sameArea':
        if (!lastRegion || !view || drawing_css) return;
        event.preventDefault();
        return read(physicalToCssRect(lastRegion, view), lastRegion);
      case 'copyTranslation':
        event.preventDefault();
        return copyResult();
      case 'copyOriginal':
        event.preventDefault();
        return result ? copy('original', result.fullSource) : undefined;
      case 'larger':
      case 'smaller': {
        // Live: the translation on the screen changes as the key is pressed.
        const next = stepTextScale(textScale, event.key === '-' || event.key === '−' ? -1 : 1);
        if (!settings || next === textScale) return;
        change({ textScale: next });
        announce(t('announce.textSize', { pct: next }));
      }
    }
  });
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => onKey.current(event);
    // mount.tsx keeps the menu of the browser away; here the button means Esc.
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('contextmenu', dismiss);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('contextmenu', dismiss);
    };
  }, [onKey, dismiss]);

  /* ---------------------------------------------------- what is on screen -- */

  const attachment: Attachment = useMemo(() => {
    if (copyError) return faultNote(copyError);
    switch (phase.kind) {
      case 'working':
        return isSlow ? workingNote(stage) : null;
      case 'result':
        return resultNote(phase.result, panelOpen);
      case 'failed':
        return faultNote(phase.error);
      default:
        return null;
    }
    // `settings` carries the language of the words.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [phase, isSlow, stage, panelOpen, copyError, settings]);

  const spoken = [
    result && isDrawn(result) ? t('announce.translation', { text: result.fullTranslation }) : '',
    attachment?.kind === 'note' ? [attachment.title, attachment.help].join(' ') : '',
  ]
    .filter(Boolean)
    .join(' ');
  useEffect(() => {
    if (spoken) announce(spoken);
  }, [spoken]);

  const measure = useMemo(() => createCanvasMeasurer(RESULT_FONT), []);
  const placed = useMemo(
    () =>
      view && result && isDrawn(result) ? placeLines(result.lines, view, textScale, measure) : [],
    [result, view, textScale, measure],
  );
  const [tagRef, tagSize] = useSize<HTMLDivElement>();

  if (phase.kind === 'broken') {
    return (
      <Centred>
        <Note
          title={phase.error.message}
          help={phase.error.action ?? null}
          button={{ label: t('panel.close'), onPress: dismiss }}
        />
      </Centred>
    );
  }
  if (!frame || !view) return null;

  // The frozen frame is rendered at 1:1 physical pixels: its CSS size is the
  // virtual desktop converted at the ratio this page renders at (ADR-0004).
  const desktop_css = physicalToCssRect(frame.virtualBounds, view);
  const [firstScreen, ...otherScreens] = frame.monitors.map((monitor) =>
    physicalToCssRect(monitor.bounds, view),
  );
  const screens_css: [Rect, ...Rect[]] = [firstScreen ?? desktop_css, ...otherScreens];

  const finished_css = 'rect_css' in phase ? phase.rect_css : null;
  const box_css = drawing_css ?? finished_css;
  const frame_css = box_css && frameAround(box_css, desktop_css);
  // While a new box is drawn, only the box is there. A slip brings all back.
  const shownLines = drawing_css ? [] : placed;
  const tag = drawing_css ? null : attachment;
  const covered_css =
    frame_css && around([frame_css, ...shownLines.map(({ rect_css }) => rect_css)]);
  const home_css = box_css && screenOf(box_css, screens_css);
  const tagPlace =
    tag && tagSize && frame_css && covered_css && home_css
      ? attachTo(frame_css, covered_css, tagSize, home_css)
      : null;

  const before_css =
    lastRegion && !drawing_css
      ? frameAround(physicalToCssRect(lastRegion, view), desktop_css, THIN_FRAME_PX)
      : null;
  const avoid_css = [covered_css, tagPlace, before_css].filter((rect) => rect !== null);
  const hint = hintFor(phase, lastRegion !== null);

  return (
    <main
      aria-label={t('overlay.name')}
      className="otr-over relative h-full w-full overflow-hidden"
    >
      <img
        src={frame.frameUrl}
        alt=""
        draggable={false}
        className="absolute top-0 left-0 max-w-none select-none"
        style={{ width: desktop_css.w, height: desktop_css.h }}
      />

      <SelectionLayer
        enabled={phase.kind !== 'working'}
        isBox={(rect_css) => isUsableSelection(cssToPhysicalRect(rect_css, view))}
        onDraw={setDrawing}
        onSelected={handleSelected}
      />

      {/* Nothing is drawn yet: the frozen screen is shown exactly as it was,
          with a line at the edge of each screen and the hint. */}
      {!box_css
        ? screens_css.map((rect_css, index) => (
            <Frame key={index} rect_css={rect_css} lines="screen" />
          ))
        : null}
      {before_css ? <Frame rect_css={before_css} lines="before" /> : null}

      {frame_css ? (
        <>
          <ResultLayer placed={shownLines} frame_css={frame_css} />
          <Frame rect_css={frame_css} lines="box" />
        </>
      ) : null}

      {tag ? (
        <Attached
          // Other words, another size: measured anew before it is shown.
          key={tag.kind === 'note' ? tag.title : tag.kind}
          ref={tagRef}
          place={tagPlace}
          pressable={tag.kind === 'bar' || !!tag.action}
        >
          {tag.kind === 'note' ? (
            <Note title={tag.title} help={tag.help} button={buttonOf(tag.action, act)} />
          ) : result ? (
            <ResultBar
              result={result}
              copied={copied !== null}
              onCopy={copyResult}
              onShowPanel={() => act('show_panel')}
            />
          ) : null}
        </Attached>
      ) : null}

      {hint
        ? (home_css ? [home_css] : screens_css).map((screen_css, index) => (
            <Hint
              key={index}
              id={hint}
              screen_css={screen_css}
              avoid_css={avoid_css}
              copied={tag?.kind === 'bar' ? null : copied}
            />
          ))
        : null}
    </main>
  );
}

/** What can be done next. While working the note says it. */
function hintFor(phase: Phase, canRepeat: boolean): MessageKey | null {
  switch (phase.kind) {
    case 'waiting':
      return canRepeat ? 'overlay.hint.drawOrRepeat' : 'overlay.hint.draw';
    case 'result':
      return phase.result.fullTranslation ? 'overlay.hint.result' : 'overlay.hint.draw';
    case 'failed':
      return 'overlay.hint.draw';
    default:
      return null;
  }
}

function buttonOf(action: NoteAction | null, act: (action: NoteAction) => void) {
  if (!action) return null;
  return {
    label: t(action === 'show_panel' ? 'bar.showPanel' : 'action.openLanguageSettings'),
    onPress: () => act(action),
  };
}

function Centred({ children }: { children: React.ReactNode }) {
  return (
    <main className="otr-over flex h-full w-full items-center justify-center">
      <div className="rounded-window border border-over-rim bg-over bg-clip-padding text-over-ink">
        {children}
      </div>
    </main>
  );
}
