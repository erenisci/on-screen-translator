import { t } from '../lib/i18n';
import { setAutostart, toAppError } from '../lib/ipc';
import type { Settings } from '../lib/types';
import { inOrder, type SettingsHandle } from '../lib/useSettings';
import { Switch } from '../ui/Switch';
import { Row } from './Row';

/**
 * The registry is the truth here, not the settings file: the core answers with
 * what it read back, because another tool may have removed the entry (F2).
 */
export function AutostartRow({
  settings,
  handle,
  hint,
}: {
  settings: Settings;
  handle: SettingsHandle;
  hint: string;
}) {
  return (
    <Row label={t('field.autostart')} hint={hint} labelsControl={false}>
      {(names) => (
        <Switch
          {...names}
          aria-labelledby={`${names.id}-label`}
          checked={settings.startWithWindows}
          onChange={(enabled) => {
            inOrder(() => setAutostart(enabled))
              .then((startWithWindows) => handle.known({ startWithWindows }))
              .catch((thrown: unknown) => handle.fault(toAppError(thrown)));
          }}
        />
      )}
    </Row>
  );
}
