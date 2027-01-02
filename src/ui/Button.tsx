import type { ComponentPropsWithRef } from 'react';

/**
 * - `plain`: an edge and a word.
 * - `first`: ink. What helps most, at most one in a window. Never yellow: it
 *   is offered, not chosen.
 * - `quiet`: no edge, beside what it belongs to.
 * - `remove`: takes something away. `ask`: the same button, asking once.
 * - `chosen`: a quiet button that is switched on.
 */
type Kind = 'plain' | 'first' | 'quiet' | 'remove' | 'ask' | 'chosen';

interface ButtonProps extends Omit<ComponentPropsWithRef<'button'>, 'disabled' | 'type'> {
  kind?: Kind;
  /** 28 instead of 32 high: header and foot of the panel. */
  small?: boolean;
  /**
   * Not possible now. Not the `disabled` of HTML: that throws the focus out of
   * a button while its own work runs, and the keyboard would start at the top.
   */
  off?: boolean;
}

const OFF: Record<Kind, string> = {
  plain: 'border-line text-off',
  first: 'border-line text-off font-semibold',
  quiet: 'border-transparent px-[9px] text-off',
  remove: 'border-line text-off',
  ask: 'border-line text-off font-semibold',
  chosen: 'border-line text-off font-semibold px-[9px]',
};

const ON: Record<Kind, string> = {
  plain: 'border-edge text-ink hover:border-soft hover:bg-hover active:bg-press',
  first:
    'border-transparent bg-plate font-semibold text-on-plate forced-color-adjust-none ' +
    'hover:bg-plate-hover active:bg-plate-press',
  quiet: 'border-transparent px-[9px] text-ink hover:bg-hover active:bg-press',
  remove: 'border-edge text-danger hover:border-soft hover:bg-hover active:bg-press',
  ask: 'border-danger bg-danger font-semibold text-on-danger forced-color-adjust-none',
  chosen:
    'border-mark-edge bg-mark px-[9px] font-semibold text-on-mark forced-color-adjust-none ' +
    'hover:bg-mark-hover active:bg-mark-press',
};

export function Button({
  kind = 'plain',
  small = false,
  off = false,
  className = '',
  onClick,
  ...rest
}: ButtonProps) {
  return (
    <button
      type="button"
      aria-disabled={off || undefined}
      onClick={off ? undefined : onClick}
      className={
        'inline-flex shrink-0 items-center justify-center gap-1.5 border whitespace-nowrap ' +
        `${small ? 'h-7' : 'h-8'} ${kind === 'chosen' ? 'rounded-mark' : 'rounded-control'} ` +
        `${kind === 'quiet' || kind === 'chosen' ? '' : 'px-[11px]'} ` +
        `${(off ? OFF : ON)[kind]} ${className}`
      }
      {...rest}
    />
  );
}
