import type { MessageKey } from './i18n';
import type { Remedy } from './types';

export interface RemedyButton {
  remedy: Remedy;
  label: MessageKey;
}

const LABELS: Record<Remedy, MessageKey> = {
  try_again: 'action.tryAgain',
  open_settings: 'action.openSettings',
  open_language_settings: 'action.openLanguageSettings',
  change_shortcut: 'notice.changeShortcut',
};

/**
 * The one button of a fault, or `null` when nothing can be pressed.
 *
 * `settingsSeen`: the person was sent to Settings and something was changed
 * there, or they came back. What helps now is to try again.
 */
export function remedyButton(
  remedy: Remedy | undefined,
  settingsSeen = false,
): RemedyButton | null {
  if (!remedy) return null;
  const now = remedy === 'open_settings' && settingsSeen ? 'try_again' : remedy;
  return { remedy: now, label: LABELS[now] };
}
