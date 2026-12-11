import { useEffect, useState } from "react";

/**
 * Delays reflecting `value` until it stays unchanged for `delayMs`.
 * Deliberately duplicated from `@/features/classes/hooks/use-debounced-value`
 * rather than imported — keeps `features/subscriptions` self-contained,
 * the same reasoning already documented at every prior copy of this hook.
 */
export function useDebouncedValue<T>(value: T, delayMs: number): T {
  const [debounced, setDebounced] = useState(value);

  useEffect(() => {
    const timeoutId = window.setTimeout(() => setDebounced(value), delayMs);
    return () => window.clearTimeout(timeoutId);
  }, [value, delayMs]);

  return debounced;
}
