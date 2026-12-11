import { useCallback, useEffect, useRef, useState } from "react";

export type WidgetStatus = "loading" | "ready" | "error" | "restricted";

export interface DashboardWidget<T> {
  data: T | null;
  status: WidgetStatus;
  /** True while a reload runs on top of already-displayed data. */
  refreshing: boolean;
  reload: () => void;
}

/**
 * Loads one dashboard widget independently of every other, so one failed
 * or restricted widget never blocks the rest. Race-safe like
 * `useChildrenList`: a superseded request is discarded. `enabled=false`
 * (the UI already knows the user lacks the permission) issues no IPC call
 * at all; a `Forbidden` rejection from the backend is shown as
 * "restricted", never as a generic failure. Loaded exactly once per
 * mount/dependency change and on an explicit `reload` — never polled.
 */
export function useDashboardWidget<T>(fetcher: () => Promise<T>, enabled: boolean, deps: readonly unknown[] = []): DashboardWidget<T> {
  const [data, setData] = useState<T | null>(null);
  const [status, setStatus] = useState<WidgetStatus>(enabled ? "loading" : "restricted");
  const [refreshing, setRefreshing] = useState(false);
  const [reloadToken, setReloadToken] = useState(0);
  const latest = useRef(0);
  const hasData = useRef(false);
  const fetcherRef = useRef(fetcher);
  fetcherRef.current = fetcher;

  useEffect(() => {
    if (!enabled) {
      setStatus("restricted");
      return;
    }
    const requestId = ++latest.current;
    if (hasData.current) setRefreshing(true);
    else setStatus("loading");

    fetcherRef.current()
      .then((result) => {
        if (requestId !== latest.current) return;
        hasData.current = true;
        setData(result);
        setStatus("ready");
        setRefreshing(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latest.current) return;
        setRefreshing(false);
        if ((err as { kind?: string } | undefined)?.kind === "Forbidden") {
          setStatus("restricted");
          return;
        }
        console.error("[dashboard] widget failed:", err);
        // Keep stale data visible on a failed refresh; only a first load fails hard.
        if (!hasData.current) setStatus("error");
      });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [enabled, reloadToken, ...deps]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);
  return { data, status, refreshing, reload };
}
