/**
 * Turn a key press into an accelerator string the core understands
 * ("Ctrl+Shift+T"). Pure, so it is tested without a DOM.
 */

export interface KeyLike {
  code: string;
  ctrlKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
  metaKey: boolean;
}

export type Recorded =
  /** Only Ctrl, Alt, Shift or Win so far. */
  | { kind: 'waiting' }
  | { kind: 'cancelled' }
  /** Would be taken away from every other program. */
  | { kind: 'needsModifier'; keys: string }
  /** A key no shortcut can be made of here. */
  | { kind: 'unusable' }
  | { kind: 'shortcut'; accelerator: string };

const MODIFIER = /^(Control|Shift|Alt|Meta|OS)(Left|Right)?$/;

/**
 * Uses `code` (the physical key) rather than `key` (the character): with
 * Shift held, or on a Turkish keyboard, `key` for the T key can be "T", "t" or
 * something else entirely, while the global shortcut is registered against
 * the physical key.
 *
 * A shortcut is a key with Ctrl, Alt or Win. Shift alone is not enough: a
 * global Shift+letter would vanish from every text field on the machine, and
 * F5 belongs to whatever program is in front.
 */
export function recordKey(press: KeyLike): Recorded {
  if (MODIFIER.test(press.code)) return { kind: 'waiting' };
  const strong = press.ctrlKey || press.altKey || press.metaKey;
  if (press.code === 'Escape' && !strong && !press.shiftKey) return { kind: 'cancelled' };

  const key = keyName(press.code);
  if (!key) return { kind: 'unusable' };

  const keys: string[] = [];
  if (press.ctrlKey) keys.push('Ctrl');
  if (press.altKey) keys.push('Alt');
  if (press.shiftKey) keys.push('Shift');
  if (press.metaKey) keys.push('Super');
  const accelerator = [...keys, key].join('+');
  return strong ? { kind: 'shortcut', accelerator } : { kind: 'needsModifier', keys: accelerator };
}

function keyName(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit\d$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1\d|2[0-4])$/.test(code)) return code;
  const named: Record<string, string> = {
    Space: 'Space',
    Enter: 'Enter',
    Tab: 'Tab',
    Backquote: '`',
    Insert: 'Insert',
    Home: 'Home',
    End: 'End',
    PageUp: 'PageUp',
    PageDown: 'PageDown',
  };
  return named[code] ?? null;
}
