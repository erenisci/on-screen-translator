import type { ReactNode } from 'react';
import { Icon } from '../ui/Icon';

/** Good news in a hint: a tick in ink. No green, and no second colour. */
export function Good({ children }: { children: ReactNode }) {
  return (
    <span className="text-ink">
      <Icon name="checkmark" size={12} className="mr-1 inline-block align-[-2px]" />
      {children}
    </span>
  );
}
