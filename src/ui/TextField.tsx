import { useEffect, useState, type ComponentPropsWithRef } from 'react';

interface TextFieldProps extends Omit<
  ComponentPropsWithRef<'input'>,
  'value' | 'onChange' | 'className'
> {
  value: string | null;
  /** Called when the person is done: the field is left, or `Enter`. Empty is `null`. */
  onDone: (value: string | null) => void;
  /** What is in it cannot be used. The row says why. */
  faulty?: boolean;
  /** 140 wide, with a button beside it. */
  short?: boolean;
}

/**
 * Saving every key would hand the core half an address. So a field keeps its
 * own draft and reports it once.
 */
export function TextField({
  value,
  onDone,
  faulty = false,
  short = false,
  ...rest
}: TextFieldProps) {
  const [draft, setDraft] = useState(value ?? '');
  useEffect(() => setDraft(value ?? ''), [value]);

  const report = () => {
    const next = draft.trim() === '' ? null : draft.trim();
    if (next !== value) onDone(next);
  };

  return (
    <input
      value={draft}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={report}
      onKeyDown={(event) => {
        if (event.key === 'Enter') report();
      }}
      spellCheck={false}
      autoComplete="off"
      aria-invalid={faulty || undefined}
      className={
        `h-8 rounded-control bg-transparent text-ellipsis text-ink ${short ? 'w-35' : 'w-60'} ` +
        (faulty
          ? 'border-2 border-danger px-[10px]'
          : 'border border-edge px-[11px] hover:border-soft hover:bg-hover')
      }
      {...rest}
    />
  );
}
