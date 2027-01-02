import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import type { ReactElement } from 'react';
import '../styles/index.css';
import { addLiveRegion } from '../lib/announce';
import { stopBrowserHabits } from '../lib/browserHabits';
import { getSettings, onSettingsChanged } from '../lib/ipc';
import { getLanguage, setLanguage } from '../lib/i18n';
import { applyTheme } from '../lib/theme';

/**
 * Shared bootstrap for all three windows. `themed` windows follow the theme
 * setting live; the overlay is drawn over the user's own screen and has no
 * theme of its own.
 */
export function mount(element: ReactElement, { themed = false } = {}): void {
  // <html lang> for screen readers and hyphenation; the language itself came
  // with the window (ADR-0009).
  setLanguage(getLanguage());
  stopBrowserHabits();
  addLiveRegion();
  if (themed) {
    applyTheme('system');
    void getSettings()
      .then((s) => applyTheme(s.theme))
      .catch(() => undefined);
    void onSettingsChanged((s) => applyTheme(s.theme));
  }
  const container = document.getElementById('root');
  if (!container) throw new Error('#root is missing from the window HTML');
  createRoot(container).render(<StrictMode>{element}</StrictMode>);
}
