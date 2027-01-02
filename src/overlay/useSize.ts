import { useCallback, useState } from 'react';
import type { Size } from './place';

/**
 * The size of an element as drawn. Known before it is shown for the first
 * time, and followed when the words in it change.
 */
export function useSize<T extends HTMLElement>() {
  const [size, setSize] = useState<Size | null>(null);
  const ref = useCallback((element: T | null) => {
    if (!element) return;
    const measure = () => setSize({ w: element.offsetWidth, h: element.offsetHeight });
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  return [ref, size] as const;
}
