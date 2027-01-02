import { useRef, type KeyboardEvent } from 'react';
import { arrowTarget } from '../lib/arrows';

interface ChoiceOfThreeProps<T extends string> {
  value: T;
  choices: readonly { value: T; label: string }[];
  onChange: (value: T) => void;
  'aria-labelledby'?: string;
}

/** Few choices, all visible: one stop for `Tab`, arrows choose. */
export function ChoiceOfThree<T extends string>({
  value,
  choices,
  onChange,
  ...aria
}: ChoiceOfThreeProps<T>) {
  const group = useRef<HTMLDivElement>(null);

  const onKeyDown = (event: KeyboardEvent) => {
    const at = choices.findIndex((choice) => choice.value === value);
    const target = arrowTarget(event.key, at, choices.length);
    const next = target === null ? undefined : choices[target];
    if (target === null || !next) return;
    event.preventDefault();
    onChange(next.value);
    group.current?.querySelectorAll('button')[target]?.focus();
  };

  return (
    <div
      ref={group}
      role="radiogroup"
      onKeyDown={onKeyDown}
      className="flex h-8 w-60 rounded-control border border-edge"
      {...aria}
    >
      {choices.map((choice) => {
        const chosen = choice.value === value;
        return (
          <button
            key={choice.value}
            type="button"
            role="radio"
            aria-checked={chosen}
            tabIndex={chosen ? 0 : -1}
            onClick={() => onChange(choice.value)}
            className={
              'min-w-0 flex-1 truncate px-1 not-first:border-l not-first:border-edge ' +
              'first:rounded-l-[3px] last:rounded-r-[3px] focus-visible:relative ' +
              (chosen ? 'otr-chosen' : 'text-ink hover:bg-hover active:bg-press')
            }
          >
            {choice.label}
          </button>
        );
      })}
    </div>
  );
}
