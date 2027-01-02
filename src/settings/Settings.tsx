import { useEffect, useState } from 'react';
import { t, type MessageKey } from '../lib/i18n';
import { closeSettings, getAppInfo, getSettingsPlace, onSettingsPlace } from '../lib/ipc';
import { remedyButton } from '../lib/remedy';
import type { AppError, AppInfo, Settings, SettingsPlace } from '../lib/types';
import { useSettings } from '../lib/useSettings';
import { Fault } from '../ui/Fault';
import { About } from './About';
import { General } from './General';
import { SideList, type ListedPlace } from './SideList';
import { Start } from './Start';
import { Title } from './Title';
import { Translation } from './Translation';

const TITLES: Record<ListedPlace, MessageKey> = {
  general: 'group.general',
  translation: 'group.translation',
  about: 'group.about',
};

/**
 * One window, three places and the first view (docs/site.md). Everything works
 * at once, so there is no button to save: a choice when it is made, a field
 * when it is left.
 */
export function SettingsWindow() {
  const handle = useSettings();
  const { settings, error } = handle;
  const info = useAppInfo(settings);
  const [place, setPlace] = useState<SettingsPlace | null>(null);
  // Whether the title takes the focus: not when the window opens, and not when
  // the side list has it.
  const [focusTitle, setFocusTitle] = useState(false);
  const [shortcutAsked, setShortcutAsked] = useState(0);

  const go = (next: SettingsPlace, withFocus: boolean) => {
    setFocusTitle(withFocus);
    setPlace(next);
    // Or coming back to General would start recording again.
    setShortcutAsked(0);
  };

  useEffect(() => {
    const pending = onSettingsPlace((next) => go(next, true));
    getSettingsPlace()
      .then((first) => setPlace((now) => now ?? first))
      .catch(() => setPlace((now) => now ?? 'general'));
    return () => {
      void pending.then((unlisten) => unlisten());
    };
  }, []);

  if (!settings || !place) {
    return error ? (
      <Fault form="line" message={error.message} help={error.action} />
    ) : (
      <p className="p-5 text-soft">{t('settings.loading')}</p>
    );
  }

  const shortcutReason =
    info?.degradedReasons.find((reason) => reason.remedy === 'change_shortcut') ?? null;
  const shortcutFault = shortcutReason?.message ?? null;
  // In the first view the shortcut is asked for in its place, not above it.
  const notices = [
    ...(error ? [error] : []),
    ...(info?.degradedReasons ?? []).filter(
      (reason) => place !== 'start' || reason !== shortcutReason,
    ),
  ];
  const changeShortcut = () => {
    setFocusTitle(false);
    setPlace('general');
    setShortcutAsked((count) => count + 1);
  };

  return (
    <div className="flex h-full flex-col">
      {notices.map((notice) => (
        <Notice key={notice.message} notice={notice} onChangeShortcut={changeShortcut} />
      ))}
      {place === 'start' ? (
        <div className="min-h-0 flex-1 overflow-y-auto">
          <Start
            settings={settings}
            handle={handle}
            shortcutFault={shortcutFault}
            focusTitle={focusTitle}
            onAllSettings={() => go('general', true)}
            // If the window cannot be closed from here, go on into Settings.
            onDone={() => void closeSettings().catch(() => go('general', true))}
          />
        </div>
      ) : (
        <div className="flex min-h-0 flex-1">
          <SideList place={place} onChange={(next) => go(next, false)} />
          <main
            key={place}
            id="place"
            role="tabpanel"
            aria-labelledby={`tab-${place}`}
            className="min-w-0 flex-1 overflow-y-auto px-8 pt-5 pb-1"
          >
            <div className="mb-2">
              <Title focus={focusTitle}>{t(TITLES[place])}</Title>
            </div>
            {place === 'general' ? (
              <General
                settings={settings}
                handle={handle}
                shortcutFault={shortcutFault}
                shortcutAsked={shortcutAsked}
              />
            ) : place === 'translation' ? (
              <Translation settings={settings} handle={handle} />
            ) : (
              <About
                version={info?.version ?? ''}
                onHowTo={() => go('start', true)}
                onFault={handle.fault}
              />
            )}
          </main>
        </div>
      )}
    </div>
  );
}

function Notice({ notice, onChangeShortcut }: { notice: AppError; onChangeShortcut: () => void }) {
  // The other remedies belong to a capture; whoever reads this is in Settings already.
  const button = notice.remedy === 'change_shortcut' ? remedyButton(notice.remedy) : null;
  return (
    <Fault
      form="line"
      message={notice.message}
      help={notice.action}
      button={button && { ...button, onPress: onChangeShortcut }}
    />
  );
}

/** Version, and what makes the app work less than fully. Asked again after every
 * change, so that what was repaired no longer stands there. */
function useAppInfo(settings: Settings | null): AppInfo | null {
  const [info, setInfo] = useState<AppInfo | null>(null);
  useEffect(() => {
    let gone = false;
    getAppInfo()
      .then((next) => {
        if (!gone) setInfo(next);
      })
      .catch(() => undefined);
    return () => {
      gone = true;
    };
    // `settings` is a new object only when something changed.
  }, [settings]);
  return info;
}
