import type { ComponentPropsWithRef } from 'react';
import { t } from '../lib/i18n';
import { languageChoices, languageLabel, normalizeLang } from '../lib/languages';
import { Select, type Choice } from './Select';

interface LanguageSelectProps extends Omit<
  ComponentPropsWithRef<typeof Select>,
  'value' | 'onChange' | 'choices'
> {
  /** `null` means automatic, and is only offered with `allowAuto`. */
  value: string | null;
  onChange: (code: string | null) => void;
  allowAuto?: boolean;
}

/** Closed it says "German"; the list adds "Deutsch", for who reads neither English nor Turkish. */
export function LanguageSelect({
  value,
  onChange,
  allowAuto = false,
  ...rest
}: LanguageSelectProps) {
  const code = value === null ? '' : normalizeLang(value);
  const choices: Choice[] = languageChoices().map((language) => ({
    value: language.code,
    label: languageLabel(language.code),
    short: language.name,
  }));
  if (allowAuto) choices.unshift({ value: '', label: t('lang.auto') });
  if (value !== null && !choices.some((choice) => choice.value === code)) {
    choices.unshift({ value: code, label: value });
  }
  return (
    <Select
      value={code}
      choices={choices}
      onChange={(next) => onChange(next === '' ? null : next)}
      {...rest}
    />
  );
}
