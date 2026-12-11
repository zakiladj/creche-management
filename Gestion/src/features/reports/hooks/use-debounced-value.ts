import { useEffect, useState } from "react";

/** Delays reflecting `value` until it stays unchanged for `delayMs`. Duplicated from other features' own `use-debounced-value.ts`, same documented tradeoff every feature's own copy makes. */
export function useDebouncedValue<T>(value: T, delayMs: number): T {
  const [debounced, setDebounced] = useState(value);

  useEffect(() => {
    const timeoutId = window.setTimeout(() => setDebounced(value), delayMs);
    return () => window.clearTimeout(timeoutId);
  }, [value, delayMs]);

  return debounced;
}
