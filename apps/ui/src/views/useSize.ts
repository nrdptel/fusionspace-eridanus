import { useCallback, useRef, useState } from 'react';

/**
 * An element's size in CSS pixels and its text's, kept as they change, and the ref that measures it.
 */
export function useSize<T extends Element>(): [
  (element: T | null) => void,
  { width: number; height: number; text: number },
] {
  const [size, setSize] = useState({ width: 0, height: 0, text: 14 });
  const observer = useRef<ResizeObserver | null>(null);
  const ref = useCallback((element: T | null) => {
    observer.current?.disconnect();
    observer.current = null;
    if (!element) return;
    observer.current = new ResizeObserver(([entry]) => {
      if (!entry) return;
      const { width, height } = entry.contentRect;
      const text = parseFloat(getComputedStyle(element).fontSize) || 14;
      setSize({ width: Math.floor(width), height: Math.floor(height), text });
    });
    observer.current.observe(element);
  }, []);
  return [ref, size];
}
