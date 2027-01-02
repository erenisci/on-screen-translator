import type { KeyPress } from './browserHabits';

/**
 * The keys of the overlay and the panel, in one list (docs/site.md, Commands).
 * Buttons do the same through the same functions; only the keys stand here.
 */
export type Command =
  'close' | 'copyTranslation' | 'copyOriginal' | 'larger' | 'smaller' | 'sameArea';

export function commandFor(press: KeyPress): Command | null {
  const isC = press.key.toLowerCase() === 'c' || press.code === 'KeyC';
  if (press.ctrlKey && !press.altKey && !press.metaKey && isC) {
    return press.shiftKey ? 'copyOriginal' : 'copyTranslation';
  }
  if (press.ctrlKey || press.altKey || press.metaKey) return null;
  switch (press.key) {
    case 'Escape':
      return 'close';
    case 'Enter':
      return 'sameArea';
    case '+':
    case '=':
      return 'larger';
    case '-':
    case '−':
      return 'smaller';
    default:
      return null;
  }
}

/** Whether the person has marked text: then `Ctrl+C` is that of Windows. */
export function hasMarkedText(): boolean {
  return (window.getSelection()?.toString() ?? '') !== '';
}

/**
 * An open select takes the first `Esc` for itself. Chromium handles it in the
 * list; this is for an engine that lets the page see the key as well.
 */
export function isListOpen(): boolean {
  try {
    return document.querySelector('select:open') !== null;
  } catch {
    return false; // An engine without `:open`.
  }
}
