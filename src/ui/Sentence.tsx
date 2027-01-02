import { Fragment, type ReactNode } from 'react';
import { split, type MessageKey } from '../lib/i18n';

/** A message with something drawn in it, mostly keys. Word order stays that of the language. */
export function Sentence({ id, slots }: { id: MessageKey; slots: Record<string, ReactNode> }) {
  return split(id).map((part, index) => (
    <Fragment key={index}>{'slot' in part ? slots[part.slot] : part.text}</Fragment>
  ));
}
