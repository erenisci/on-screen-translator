import { useEffect, useRef, useState } from 'react';
import { announce } from '../lib/announce';
import { t } from '../lib/i18n';
import { setHotkey, toAppError } from '../lib/ipc';
import { keyNames, keysText } from '../lib/keyNames';
import { inOrder } from '../lib/useSettings';
import { KeyCaps } from '../ui/KeyCaps';
import { Sentence } from '../ui/Sentence';
import { recordKey } from './hotkey';
import { Row } from './Row';

interface ShortcutRowProps {
  current: string;
  /** What the core reports as in force. */
  onChanged: (hotkey: string) => void;
  /** Why no shortcut works at all, if so. */
  fault: string | null;
  /** Raised by *Change shortcut* in the message above: starts recording. */
  asked: number;
}

/**
 * Pressing the keys is easier and safer than typing "Alt+Shift+T". A taken
 * shortcut is named here and the old one stays (FR-12): the core says what is
 * registered, not what was pressed.
 */
export function ShortcutRow({ current, onChanged, fault, asked }: ShortcutRowProps) {
  const field = useRef<HTMLButtonElement>(null);
  const [recording, setRecording] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    if (asked === 0) return;
    field.current?.focus();
    setProblem(null);
    setRecording(true);
  }, [asked]);

  const apply = (accelerator: string) => {
    setRecording(false);
    setProblem(null);
    // Pressing the old keys again is worth a try when they are not registered.
    if (accelerator === current && !fault) return;
    inOrder(() => setHotkey(accelerator))
      .then((result) => {
        if (!result.ok) {
          setProblem(result.message);
          return;
        }
        onChanged(result.active);
        announce(t('shortcut.changed', { keys: keysText(result.active) }));
      })
      .catch((thrown: unknown) => setProblem(toAppError(thrown).message));
  };

  const shownProblem = problem ?? (recording ? null : fault);
  useEffect(() => {
    if (problem) announce(problem);
  }, [problem]);

  return (
    <Row
      label={t('field.shortcut')}
      labelsControl={false}
      faulty={shownProblem !== null}
      hint={
        shownProblem ??
        (recording ? (
          <Sentence id="shortcut.recordingHint" slots={{ esc: <KeyCaps small keys={['Esc']} /> }} />
        ) : (
          t('hint.shortcut')
        ))
      }
    >
      {(names) => (
        <button
          {...names}
          ref={field}
          type="button"
          aria-label={
            recording ? t('shortcut.recording') : t('shortcut.name', { keys: keysText(current) })
          }
          onClick={() => {
            setRecording(true);
            setProblem(null);
          }}
          onBlur={() => {
            if (recording) setProblem(null);
            setRecording(false);
          }}
          onKeyDown={(event) => {
            if (!recording) return;
            // `Tab` alone goes on to the next control, as everywhere.
            if (event.code === 'Tab' && !event.ctrlKey && !event.altKey && !event.metaKey) return;
            event.preventDefault();
            if (event.repeat) return;
            const recorded = recordKey(event);
            switch (recorded.kind) {
              case 'waiting':
                return;
              case 'cancelled':
                setRecording(false);
                setProblem(null);
                return;
              case 'needsModifier':
                setProblem(t('shortcut.needsModifier', { keys: keysText(recorded.keys) }));
                return;
              case 'unusable':
                setProblem(t('shortcut.unusableKey'));
                return;
              case 'shortcut':
                apply(recorded.accelerator);
            }
          }}
          className={
            'flex h-8 w-60 items-center rounded-control bg-transparent text-left ' +
            (shownProblem && !recording
              ? 'border-2 border-danger px-[10px] '
              : 'border border-edge px-[11px] hover:border-soft hover:bg-hover active:bg-press ') +
            (recording ? 'text-soft outline-2 outline-offset-2 outline-ink' : '')
          }
        >
          {recording ? t('shortcut.recording') : <KeyCaps keys={keyNames(current)} />}
        </button>
      )}
    </Row>
  );
}
