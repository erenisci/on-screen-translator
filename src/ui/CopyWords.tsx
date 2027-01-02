import { t } from '../lib/i18n';
import { Icon } from './Icon';

/**
 * Icon and word, and for a moment tick and "Copied" in the same width. The
 * shorter of the two keeps to the side the button is aligned to.
 */
export function CopyWords({ copied, side = 'end' }: { copied: boolean; side?: 'start' | 'end' }) {
  const words = [
    { icon: 'copy', text: t('panel.copy'), shown: !copied },
    { icon: 'checkmark', text: t('panel.copied'), shown: copied },
  ] as const;
  return (
    <span className="inline-grid">
      {words.map(({ icon, text, shown }) => (
        <span
          key={icon}
          aria-hidden={!shown}
          className={`col-start-1 row-start-1 inline-flex items-center gap-1.5 ${side === 'end' ? 'justify-end' : ''} ${shown ? '' : 'invisible'}`}
        >
          <Icon name={icon} />
          {text}
        </span>
      ))}
    </span>
  );
}
