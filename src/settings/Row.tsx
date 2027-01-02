import { useId, useRef, type ReactNode } from 'react';

/** What a control needs from its row to be named and explained to a screen reader. */
export interface RowNames {
  id: string;
  'aria-describedby': string;
}

interface RowProps {
  label: string;
  hint?: ReactNode;
  /** The hint says what is wrong. */
  faulty?: boolean;
  /** `false` when the control is a button: a click on the words must not press it. */
  labelsControl?: boolean;
  /** 52 instead of 60 high: About. */
  low?: boolean;
  children: (names: RowNames) => ReactNode;
}

/**
 * A label with its hint at the left, the control at the right, a line between
 * two rows. The layout of Windows' own settings, so nothing has to be learned.
 */
export function Row({
  label,
  hint,
  faulty = false,
  labelsControl = true,
  low = false,
  children,
}: RowProps) {
  const id = useId();
  const names: RowNames = { id, 'aria-describedby': `${id}-hint` };
  const labelClass = 'block font-semibold';
  return (
    <div
      className={`flex items-center gap-4 border-line py-2 not-last:border-b ${low ? 'min-h-13' : 'min-h-15'}`}
    >
      <div className="min-w-0 flex-1">
        {labelsControl ? (
          <label htmlFor={id} className={labelClass}>
            {label}
          </label>
        ) : (
          <span id={`${id}-label`} className={labelClass}>
            {label}
          </span>
        )}
        {hint ? (
          <Hint id={`${id}-hint`} faulty={faulty}>
            {hint}
          </Hint>
        ) : null}
      </div>
      <div className="flex shrink-0 items-center gap-2">{children(names)}</div>
    </div>
  );
}

/** Two lines at most; what does not fit is shown by pointing at it. */
export function Hint({
  id,
  faulty = false,
  children,
}: {
  id?: string;
  faulty?: boolean;
  children: ReactNode;
}) {
  const ref = useRef<HTMLParagraphElement>(null);
  return (
    <p
      id={id}
      ref={ref}
      onPointerEnter={() => {
        const hint = ref.current;
        if (hint) hint.title = hint.scrollHeight > hint.clientHeight ? hint.innerText : '';
      }}
      className={`line-clamp-2 text-hint ${faulty ? 'text-danger' : 'text-soft'}`}
    >
      {children}
    </p>
  );
}
