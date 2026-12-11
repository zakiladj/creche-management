import { useEffect, useState } from "react";

/**
 * Delays reflecting `value` until it stays unchanged for `delayMs`.
 * Deliberately duplicated from `@/features/children/hooks/use-debounced-value`
 * rather than imported — keeps `features/parents` self-contained the same
 * way `SortDirection` was kept self-contained in `types/parent.ts` (Step
 * 9.6.1), instead of reaching into a sibling feature for something this
 * small and generic.
 */
export function useDebouncedValue<T>(value: T, delayMs: number): T {
  const [debounced, setDebounced] = useState(value);

  useEffect(() => {
    const timeoutId = window.setTimeout(() => setDebounced(value), delayMs);
    return () => window.clearTimeout(timeoutId);
  }, [value, delayMs]);

  return debounced;
}
