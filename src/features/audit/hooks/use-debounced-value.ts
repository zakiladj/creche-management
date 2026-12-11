import { useEffect, useState } from "react";

/** Delays reflecting `value` until it stays unchanged for `delayMs` — duplicated per the project's own established convention (each feature owns its own copy rather than importing across feature boundaries). */
export function useDebouncedValue<T>(value: T, delayMs: number): T {
  const [debounced, setDebounced] = useState(value);

  useEffect(() => {
    const timeoutId = window.setTimeout(() => setDebounced(value), delayMs);
    return () => window.clearTimeout(timeoutId);
  }, [value, delayMs]);

  return debounced;
}
