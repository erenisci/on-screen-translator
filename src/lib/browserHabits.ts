/**
 * What a browser does by itself and a program does not: reload, print, save
 * the page, search in it, zoom, open a menu of its own. On the overlay *Save
 * as* and *Print* could even put the frozen screen on the disk (invariant 5).
 *
 * Installed once per window, in `mount.tsx`. Each page decides alone what its
 * own keys do (`commands.ts`).
 */

export interface KeyPress {
  key: string;
  code: string;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
}

/** Print, save, reload, find, find next, source, downloads, open, history, new window, new tab. */
const BROWSER_LETTERS = new Set(['p', 's', 'r', 'f', 'g', 'u', 'j', 'o', 'h', 'n', 't']);
const ZOOM_KEYS = new Set(['+', '-', '=', '0', '−', '_']);
/** Find next, reload, caret browsing. */
const BROWSER_KEYS = new Set(['F3', 'F5', 'F7', 'BrowserBack', 'BrowserForward', 'BrowserRefresh']);

/** The letter of the key: its character, or its place on a keyboard without Latin letters. */
function letterOf(press: KeyPress): string {
  const key = press.key.toLowerCase();
  if (/^[a-z]$/.test(key)) return key;
  return /^Key[A-Z]$/.test(press.code) ? press.code.slice(3).toLowerCase() : '';
}

export function isBrowserShortcut(press: KeyPress): boolean {
  if (BROWSER_KEYS.has(press.key)) return true;
  if (press.altKey && !press.ctrlKey)
    return press.key === 'ArrowLeft' || press.key === 'ArrowRight';
  // Ctrl together with Alt is AltGr: on many keyboards it types a letter.
  if (!press.ctrlKey || press.altKey) return false;
  return (
    BROWSER_LETTERS.has(letterOf(press)) ||
    ZOOM_KEYS.has(press.key) ||
    /^Numpad(Add|Subtract|0)$/.test(press.code)
  );
}

/** Text fields keep the menu of Windows, for pasting a key or an address. */
function isTextField(target: EventTarget | null): boolean {
  return target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;
}

export function stopBrowserHabits(): void {
  window.addEventListener('contextmenu', (event) => {
    if (!isTextField(event.target)) event.preventDefault();
  });
  window.addEventListener('keydown', (event) => {
    if (isBrowserShortcut(event)) event.preventDefault();
  });
  window.addEventListener(
    'wheel',
    (event) => {
      if (event.ctrlKey) event.preventDefault();
    },
    { passive: false },
  );
}
