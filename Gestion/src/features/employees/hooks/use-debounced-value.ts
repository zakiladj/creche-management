import { useEffect, useState } from "react";

/**
 * Delays reflecting `value` until it stays unchanged for `delayMs`.
 * Deliberately duplicated from `@/features/parents/hooks/use-debounced-value`
 * rather than imported — keeps `features/employees` self-contained, the
 * same reasoning already documented there for duplicating it from
 * `@/features/children/hooks/use-debounced-value`.
 */
export function useDebouncedValue<T>(value: T, delayMs: number): T {
  const [debounced, setDebounced] = useState(value);

  useEffect(() => {
    const timeoutId = window.setTimeout(() => setDebounced(value), delayMs);
    return () => window.clearTimeout(timeoutId);
  }, [value, delayMs]);

  return debounced;
}
