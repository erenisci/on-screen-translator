/**
 * The text size steps (Settings → Text size), shared by the Settings select,
 * the panel's A−/A+ and the overlay's +/− keys. Must match `TEXT_SCALES` in
 * src-tauri/src/settings.rs — the core resets anything else to 100.
 */
import { getSettings, saveSettings } from './ipc';

export const TEXT_SCALES = [100, 125, 150, 175, 200] as const;

/** The next size up (+1) or down (−1), staying on the list. */
export function stepTextScale(current: number, direction: 1 | -1): number {
  const index = TEXT_SCALES.findIndex((pct) => pct >= current);
  const at = index === -1 ? TEXT_SCALES.length - 1 : index;
  const exact = TEXT_SCALES[at] === current;
  const next = direction === 1 ? (exact ? at + 1 : at) : at - 1;
  return TEXT_SCALES[Math.min(Math.max(next, 0), TEXT_SCALES.length - 1)] ?? current;
}

/** Persist one step; every open window hears about it (otr://settings-changed). */
export async function changeTextScale(direction: 1 | -1): Promise<number> {
  const settings = await getSettings();
  const textScale = stepTextScale(settings.textScale, direction);
  if (textScale === settings.textScale) return textScale;
  const stored = await saveSettings({ ...settings, textScale });
  return stored.textScale;
}
