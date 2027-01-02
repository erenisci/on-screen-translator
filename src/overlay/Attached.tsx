import type { ReactNode, Ref } from 'react';
import { t } from '../lib/i18n';
import { languageName } from '../lib/languages';
import type { TranslateResult } from '../lib/types';
import { Button } from '../ui/Button';
import { CopyWords } from '../ui/CopyWords';
import { Icon } from '../ui/Icon';
import type { Attached as Place } from './place';

/** One dark body for bar and notes: hangs on the frame like a tab. */
const SHAPE: Record<Place['side'], string> = {
  below: 'rounded-b-window border-t-0',
  above: 'rounded-t-window border-b-0',
  inside: 'rounded-t-window border-b-0',
};

export function Attached({
  ref,
  place,
  children,
  pressable,
}: {
  ref: Ref<HTMLDivElement>;
  /** `null` while its size is not known yet. */
  place: Place | null;
  /** Without a button the mouse goes through, and a box may begin here. */
  pressable: boolean;
  children: ReactNode;
}) {
  return (
    <div
      ref={ref}
      className={
        'absolute z-30 w-max border border-over-rim bg-over bg-clip-padding text-over-ink ' +
        `${SHAPE[place?.side ?? 'below']} ${pressable ? '' : 'pointer-events-none'}`
      }
      style={{
        left: place?.x ?? 0,
        top: place?.y ?? 0,
        visibility: place ? undefined : 'hidden',
      }}
    >
      {children}
    </div>
  );
}

export function Note({
  title,
  help,
  button,
}: {
  title: string;
  help: string | null;
  button?: { label: string; onPress: () => void } | null;
}) {
  return (
    <div className="max-w-[420px] px-3.5 py-2.5">
      <p>{title}</p>
      {help ? <p className="text-hint text-over-soft">{help}</p> : null}
      {button ? (
        <Button kind="first" className="mt-2" onClick={button.onPress}>
          {button.label}
        </Button>
      ) : null}
    </div>
  );
}

const PART = 'flex h-full items-center gap-2 border-l border-over-line px-3.5';
const PRESSABLE = `${PART} hover:bg-hover active:bg-press`;

/** What can be done with a result that has no panel. */
export function ResultBar({
  result,
  copied,
  onCopy,
  onShowPanel,
}: {
  result: TranslateResult;
  copied: boolean;
  onCopy: () => void;
  onShowPanel: () => void;
}) {
  const source =
    result.sourceLang === 'auto' ? t('panel.unknownSource') : languageName(result.sourceLang);
  return (
    <div
      role="toolbar"
      aria-label={t('bar.name')}
      className="flex h-10 items-center whitespace-nowrap"
    >
      <span className="flex items-center gap-2 px-3.5">
        {source}
        <Icon name="arrowRight" size={12} />
        <span className="rounded-mark bg-mark px-[7px] pt-px pb-0.5 font-semibold text-on-mark">
          {languageName(result.targetLang)}
        </span>
      </span>
      <button
        type="button"
        aria-label={copied ? t('panel.copied') : t('panel.copyTranslation')}
        onClick={onCopy}
        className={PRESSABLE}
      >
        <CopyWords copied={copied} side="start" />
        <kbd className="font-ui text-hint text-over-soft">Ctrl+C</kbd>
      </button>
      <button type="button" onClick={onShowPanel} className={`${PRESSABLE} rounded-br-[5px]`}>
        {t('bar.showPanel')}
      </button>
    </div>
  );
}
