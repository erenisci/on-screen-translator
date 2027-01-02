import { t } from './i18n';

/** What stands on the keys of an accelerator as the core writes it ("Super+Shift+Space"). */
export function keyNames(accelerator: string): string[] {
  return accelerator
    .split('+')
    .filter((key) => key !== '')
    .map((key) => (key === 'Super' ? 'Win' : key === 'Space' ? t('keyName.space') : key));
}

/** The same in one piece, for sentences and the screen reader. */
export const keysText = (accelerator: string): string => keyNames(accelerator).join('+');
