import type { ThemePreference } from './types';

/**
 * Resolve the user's theme preference to "light" or "dark" and put it on the
 * document root, where the CSS (and Tailwind's `dark:` variant) reads it.
 *
 * "system" follows Windows live: the media query fires when the user flips
 * the OS theme with a window open.
 */
export function resolveTheme(preference: ThemePreference, systemPrefersDark: boolean) {
  if (preference === 'system') return systemPrefersDark ? 'dark' : 'light';
  return preference;
}

let current: ThemePreference = 'system';
const media =
  typeof window !== 'undefined' ? window.matchMedia('(prefers-color-scheme: dark)') : null;

function paint(): void {
  document.documentElement.dataset.theme = resolveTheme(current, media?.matches ?? false);
}

export function applyTheme(preference: ThemePreference): void {
  current = preference;
  paint();
}

media?.addEventListener('change', paint);
