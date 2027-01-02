import type { KeyboardEvent } from 'react';
import { arrowTarget } from '../lib/arrows';
import { t, type MessageKey } from '../lib/i18n';
import type { SettingsPlace } from '../lib/types';
import { Icon } from '../ui/Icon';
import type { IconName } from '../ui/icons';

export type ListedPlace = Exclude<SettingsPlace, 'start'>;

const PLACES: readonly { place: ListedPlace; label: MessageKey; icon: IconName }[] = [
  { place: 'general', label: 'group.general', icon: 'settings' },
  { place: 'translation', label: 'group.translation', icon: 'localLanguage' },
  { place: 'about', label: 'group.about', icon: 'info' },
];

/** One stop for `Tab`; arrows change the place, `Tab` goes into it. */
export function SideList({
  place,
  onChange,
}: {
  place: ListedPlace;
  onChange: (place: ListedPlace) => void;
}) {
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const at = PLACES.findIndex((entry) => entry.place === place);
    const target = arrowTarget(event.key, at, PLACES.length);
    const next = target === null ? undefined : PLACES[target];
    if (target === null || !next) return;
    event.preventDefault();
    onChange(next.place);
    event.currentTarget.querySelectorAll('button')[target]?.focus();
  };

  return (
    <div
      role="tablist"
      aria-orientation="vertical"
      aria-label={t('settings.places')}
      onKeyDown={onKeyDown}
      className="w-42 shrink-0 border-line bg-side px-3 py-5 forced-colors:border-r"
    >
      {PLACES.map((entry) => {
        const chosen = entry.place === place;
        return (
          <button
            key={entry.place}
            id={`tab-${entry.place}`}
            type="button"
            role="tab"
            aria-selected={chosen}
            aria-controls="place"
            tabIndex={chosen ? 0 : -1}
            onClick={() => onChange(entry.place)}
            className="flex h-9 w-full items-center gap-2.5 rounded-control px-2 text-left text-ink hover:bg-hover active:bg-press"
          >
            <Icon name={entry.icon} />
            <span className={`rounded-mark px-[7px] pt-px pb-0.5 ${chosen ? 'otr-chosen' : ''}`}>
              {t(entry.label)}
            </span>
          </button>
        );
      })}
    </div>
  );
}
