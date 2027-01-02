import { useEffect, useRef, type ReactNode } from 'react';

/**
 * The title of a place. Takes the focus when the place was opened by something
 * that is gone now (*How to use*, *All settings*), so that the keyboard and the
 * screen reader go on from here and not from nowhere.
 */
export function Title({ children, focus }: { children: ReactNode; focus: boolean }) {
  const ref = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (focus) ref.current?.focus();
  }, [focus]);
  return (
    <h1 ref={ref} tabIndex={-1} className="font-title text-title font-bold">
      {children}
    </h1>
  );
}
