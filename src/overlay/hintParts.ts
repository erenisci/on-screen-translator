import { split, type MessageKey, type MessagePart } from '../lib/i18n';

/** The parts of a hint stand apart; in the message " · " separates them. */
export function hintParts(id: MessageKey): MessagePart[][] {
  const parts: MessagePart[][] = [[]];
  for (const piece of split(id)) {
    if ('slot' in piece) {
      parts.at(-1)?.push(piece);
      continue;
    }
    piece.text.split(' · ').forEach((text, index) => {
      if (index > 0) parts.push([]);
      if (text !== '') parts.at(-1)?.push({ text });
    });
  }
  return parts;
}
