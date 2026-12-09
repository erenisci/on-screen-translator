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

/**
 * Uses `code` (the physical key) rather than `key` (the character): with
 * Shift held, or on a Turkish keyboard, `key` for the T key can be "T", "t" or
 * something else entirely, while the global shortcut is registered against
 * the physical key.
 *
 * Returns `null` until the press is a usable binding: a modifier plus one
 * non-modifier key. A bare letter as a global hotkey would swallow that letter
 * in every app on the machine.
 */
export function acceleratorFromEvent(event: KeyLike): string | null {
  const key = keyName(event.code);
  if (!key) return null;

  const modifiers: string[] = [];
  if (event.ctrlKey) modifiers.push('Ctrl');
  if (event.altKey) modifiers.push('Alt');
  if (event.shiftKey) modifiers.push('Shift');
  if (event.metaKey) modifiers.push('Super');

  // Function keys are rarely taken by apps and are fine alone with a modifier;
  // everything else needs at least one non-Shift modifier, or Shift+letter
  // would be stolen from every text field on the system.
  const hasStrongModifier = event.ctrlKey || event.altKey || event.metaKey;
  if (!hasStrongModifier && !/^F\d+$/.test(key)) return null;

  return [...modifiers, key].join('+');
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
