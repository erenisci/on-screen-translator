import { Fragment } from 'react';
import { t, type MessageKey } from '../lib/i18n';
import type { Copied } from '../lib/useCopy';
import type { Rect } from '../lib/types';
import { Icon } from '../ui/Icon';
import { KeyCaps } from '../ui/KeyCaps';
import { hintParts } from './hintParts';
import { hintOn } from './place';
import { useSize } from './useSize';

const KEYS: Record<string, readonly string[]> = {
  esc: ['Esc'],
  enter: ['Enter'],
  copy: ['Ctrl', 'C'],
  larger: ['+'],
  smaller: ['−'],
};

/** What can be done next, on one screen. Lets the mouse through: a box may begin on it. */
export function Hint({
  id,
  screen_css,
  avoid_css,
  copied,
}: {
  id: MessageKey;
  screen_css: Rect;
  avoid_css: readonly Rect[];
  /** Said here for a moment when there is no button that could say it. */
  copied: Copied | null;
}) {
  const [ref, size] = useSize<HTMLDivElement>();
  const place_css = size && hintOn(screen_css, size, avoid_css);
  return (
    <div
      ref={ref}
      className="pointer-events-none absolute z-30 flex w-max flex-wrap justify-center gap-x-[22px] gap-y-1 rounded-window border border-over-rim bg-over bg-clip-padding px-4 py-[9px] text-over-ink"
      style={{
        left: place_css?.x ?? 0,
        top: place_css?.y ?? 0,
        maxWidth: screen_css.w - 40,
        visibility: place_css ? undefined : 'hidden',
      }}
    >
      {copied ? (
        <span className="inline-flex items-center gap-1.5">
          <Icon name="checkmark" />
          {t(copied === 'translation' ? 'announce.copiedTranslation' : 'announce.copiedOriginal')}
        </span>
      ) : (
        hintParts(id).map((part, index) => (
          <span key={index} className="inline-flex items-center gap-[7px] whitespace-nowrap">
            {part.map((piece, at) => (
              <Fragment key={at}>
                {'slot' in piece ? <KeyCaps keys={KEYS[piece.slot] ?? []} /> : piece.text.trim()}
              </Fragment>
            ))}
          </span>
        ))
      )}
    </div>
  );
}
