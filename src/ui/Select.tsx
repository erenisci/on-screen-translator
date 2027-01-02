import type { ComponentPropsWithRef } from 'react';
import { Icon } from './Icon';

export interface Choice {
  value: string;
  label: string;
  /** Shown while the list is closed, if it should say less than the entry in the list. */
  short?: string;
}

interface SelectProps extends Omit<
  ComponentPropsWithRef<'select'>,
  'onChange' | 'value' | 'className' | 'children'
> {
  value: string;
  choices: readonly Choice[];
  onChange: (value: string) => void;
  /** Yellow and only as wide as its word: the language in the header of the panel. */
  marked?: boolean;
}

/** The select of Windows with our face. The list itself stays that of the system. */
export function Select({ value, choices, onChange, marked = false, ...rest }: SelectProps) {
  const shown = choices.find((choice) => choice.value === value);
  const closed = shown?.short ?? shown?.label ?? '';
  return (
    <span
      className={`relative inline-grid shrink-0 items-center ${marked ? 'h-7 text-on-mark' : 'h-8 w-60'}`}
    >
      {marked ? (
        // A select is as wide as its longest entry; this word gives the width instead.
        <span aria-hidden className="invisible pr-9 pl-[10px] font-semibold whitespace-nowrap">
          {closed}
        </span>
      ) : null}
      <select
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className={
          'absolute inset-0 w-full appearance-none overflow-hidden border text-ellipsis ' +
          (marked
            ? 'rounded-mark border-mark-edge bg-mark pr-8 pl-[9px] font-semibold text-on-mark ' +
              'forced-color-adjust-none not-disabled:hover:bg-mark-hover not-disabled:active:bg-mark-press ' +
              'disabled:opacity-100'
            : 'rounded-control border-edge bg-transparent pr-7 pl-[11px] text-ink ' +
              'not-disabled:hover:border-soft not-disabled:hover:bg-hover not-disabled:active:bg-press ' +
              'disabled:border-line disabled:text-off disabled:opacity-100')
        }
        {...rest}
      >
        {choices.map((choice) => (
          <option key={choice.value} value={choice.value}>
            {choice === shown ? closed : choice.label}
          </option>
        ))}
      </select>
      <Icon name="chevronDown" size={12} className="pointer-events-none absolute right-[11px]" />
    </span>
  );
}
