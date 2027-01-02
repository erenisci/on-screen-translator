import { t } from '../lib/i18n';
import type { RemedyButton } from '../lib/remedy';
import { Button } from './Button';
import { Icon } from './Icon';

interface FaultProps {
  /** What happened. */
  message: string;
  /** What helps. */
  help?: string | undefined;
  button?: (RemedyButton & { onPress: () => void; busy?: string | undefined }) | null;
  /** `line`: over the full width of Settings. `block`: a section of the panel. */
  form: 'line' | 'block';
}

/** One fault: what happened, what helps, and one button or none. */
export function Fault({ message, help, button, form }: FaultProps) {
  const line = form === 'line';
  return (
    <div
      role="alert"
      className={
        'flex gap-3 ' +
        (line
          ? 'min-h-11 shrink-0 items-center border-b border-line py-1.5 pr-4 pl-5'
          : 'items-start pt-4 pr-4 pb-[18px] pl-[18px]')
      }
    >
      <Icon name="warning" className={`text-danger ${line ? '' : 'mt-0.5'}`} />
      <div className="min-w-0 flex-1 wrap-anywhere select-text">
        <strong className="font-semibold">{message}</strong>
        {help ? line ? ` ${help}` : <p className="text-soft">{help}</p> : null}
      </div>
      {button ? (
        <Button kind="first" off={button.busy !== undefined} onClick={button.onPress}>
          {button.busy ?? t(button.label)}
        </Button>
      ) : null}
    </div>
  );
}
