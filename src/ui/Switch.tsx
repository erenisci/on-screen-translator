import type { ComponentPropsWithRef } from 'react';

interface SwitchProps extends Omit<
  ComponentPropsWithRef<'button'>,
  'onChange' | 'onClick' | 'className'
> {
  checked: boolean;
  onChange: (checked: boolean) => void;
}

/** Position, filling and edge say the same as the colour. */
export function Switch({ checked, onChange, ...rest }: SwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      className={
        'group relative h-[22px] w-11 shrink-0 rounded-full border-2 forced-color-adjust-none ' +
        (checked
          ? 'border-mark-edge bg-mark hover:bg-mark-hover active:bg-mark-press'
          : 'border-edge bg-page hover:border-soft')
      }
      {...rest}
    >
      <span
        className={
          'absolute top-0.5 left-0.5 size-3.5 rounded-full transition-transform duration-120 ' +
          (checked ? 'translate-x-[22px] bg-on-mark' : 'bg-edge group-hover:bg-soft')
        }
      />
    </button>
  );
}
