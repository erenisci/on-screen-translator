import type { ReactNode } from 'react';

/** A small action inside a hint: opens a page in the browser. */
export function InlineAction({ children, onClick }: { children: ReactNode; onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="rounded-mark text-ink underline underline-offset-2 hover:bg-hover active:bg-press"
    >
      {children}
    </button>
  );
}
